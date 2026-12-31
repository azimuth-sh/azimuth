//! Where the tree stands: each Check's fingerprint on the tree of the repository its suite lives
//! in, and its state from that repository's local records. Reading commands and the planning of
//! a run both start here.

use std::collections::{BTreeMap, BTreeSet};

use crate::commands::structure;
use crate::fingerprint::{self, Fingerprint, OfSuite, Providers};
use crate::git::Git;
use crate::harness::SuiteLog;
use crate::graph::{self, Fault, Graph, OfRepository};
use crate::markers::{self, Marker};
use crate::model::Check;
use crate::project::Suite;
use crate::reading::ReadingError;
use crate::repository::RepositoryFile;
use crate::review::standing::{self, Review};
use crate::runners;
use crate::source::{Disk, Source};
use crate::structure::{self as profile, StructureProfile};
use crate::state::{Evaluation, Evaluator, OwedBy, State, Why};
use crate::store::{Records, Store};
use crate::tree::Tree;
use crate::verdicts::{CodeParts, Inputs, TestPlace};
use crate::workspace::{Checkout, Workspace};

/// One repository read: its tree, its markers and its local records.
pub struct Home<'w> {
    pub repository: &'w str,
    pub git: &'w Git,
    pub tree: Tree,
    pub object_format: String,
    pub store: Store,
    pub records: Records,
    pub markers: Vec<Marker>,
}

/// Where a Check lives, as far as the checkouts this worktree names show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place<'s> {
    /// In the suites of the repository this command runs in.
    Here,
    /// In the suites of another repository that a checkout stands for.
    Elsewhere(&'s str),
    /// In a suite of a repository whose checkout this worktree does not name.
    Unread,
}

pub struct Survey<'w> {
    pub workspace: &'w Workspace,
    /// This repository first, then each checkout in the order of the checkouts file.
    pub homes: Vec<Home<'w>>,
    pub markers: Vec<Marker>,
    pub fingerprints: BTreeMap<String, Fingerprint>,
    pub evaluations: BTreeMap<String, Evaluation>,
    /// What the graph builders of this repository report.
    pub code: graph::Read,
    /// The graphs of each checkout whose builders were started.
    pub checkout_code: BTreeMap<&'w str, graph::Read>,
    /// The review of each Requirement that requires one, once `judge_reviews` filled it.
    pub reviews: BTreeMap<String, Review>,
    /// The failed builders, of this repository and of each checkout read.
    pub faults: Vec<String>,
}

impl<'w> Survey<'w> {
    /// `builds` says of a checkout's repository whether its Checks are computed, which takes its
    /// graph builders.
    pub fn take(workspace: &'w Workspace, builds: &dyn Fn(&str) -> bool) -> Result<Survey<'w>, Fault> {
        let mut homes = vec![home(workspace, &workspace.repository.name, &workspace.git).map_err(Fault::Builder)?];
        for checkout in &workspace.checkouts {
            homes.push(home(workspace, &checkout.repository, &checkout.git).map_err(Fault::Builder)?);
        }
        let markers: Vec<Marker> = homes.iter().flat_map(|home| home.markers.iter().map(clone_marker)).collect();
        let mut survey = Survey {
            workspace,
            homes,
            markers,
            fingerprints: BTreeMap::new(),
            evaluations: BTreeMap::new(),
            code: graph::Read::default(),
            checkout_code: BTreeMap::new(),
            reviews: BTreeMap::new(),
            faults: Vec::new(),
        };
        // Both lists follow the order of the homes.
        let mut reads = vec![graph::read_each(&OfRepository::here(workspace))?];
        let mut checkout_profiles = Vec::new();
        let mut built = Vec::new();
        for checkout in &workspace.checkouts {
            let holds_checks = workspace.model.checks.iter().any(|check| survey.suite_repository_of(&check.id) == Some(&checkout.repository));
            built.push(holds_checks && builds(&checkout.repository));
            let (read, profiles) = if holds_checks && builds(&checkout.repository) {
                read_checkout(workspace, checkout)?
            } else {
                Default::default()
            };
            reads.push(read);
            checkout_profiles.push(profiles);
        }
        let profiles: Vec<&[StructureProfile]> = std::iter::once(workspace.structure_profiles.as_slice())
            .chain(checkout_profiles.iter().map(Vec::as_slice))
            .collect();
        let files: Vec<&RepositoryFile> = std::iter::once(&workspace.repository)
            .chain(workspace.checkouts.iter().map(|checkout| &checkout.file))
            .collect();
        let graphs: Vec<Vec<&Graph>> = reads.iter().map(|read| read.graphs.iter().collect()).collect();
        let areas: Vec<_> = profiles.iter().zip(&graphs).map(|(profiles, graphs)| structure::areas_of(profiles, graphs)).collect();
        let parts: Vec<CodeParts> = (0..survey.homes.len())
            .map(|index| CodeParts::new(&workspace.project, files[index], profiles[index], &reads[index], &areas[index]))
            .collect();
        let mut providers = Vec::new();
        for (index, home) in survey.homes.iter().enumerate() {
            providers.push(Providers::new(graphs[index].iter().copied(), profile_ids(profiles[index], home).map_err(Fault::Builder)?));
        }
        let mut planned = Vec::new();
        // The tests of each suite that reached a link which no need finder read.
        let mut unread: BTreeMap<&str, BTreeSet<TestPlace>> = BTreeMap::new();
        for check in &workspace.model.checks {
            let place = survey.place(&check.id);
            let index = survey.home_index_of(&check.id).unwrap_or(0);
            let home = &survey.homes[index];
            let suite = survey.suite_of(&check.id).and_then(|suite| workspace.project.suite(suite));
            let read_suite = suite.filter(|suite| place != Place::Unread && parts[index].reads(suite));
            let markers: Vec<&Marker> = home
                .markers
                .iter()
                .filter(|marker| marker.check == check.id && read_suite.is_some_and(|suite| marker.suite == suite.name))
                .collect();
            let mut unnarrowed = BTreeSet::new();
            let disk = Disk { root: home.git.root() };
            let mut inputs: Option<Inputs<'_, '_>> = read_suite.and_then(|suite| {
                let pin = runners::pin_file(&suite.adapter, &suite.path, &|path| home.tree.files.contains_key(path), &|path| disk.read_text(path));
                parts[index].of_check(suite, &markers, pin).map_err(|causes| unnarrowed = causes).ok()
            });
            if let Some(suite) = read_suite {
                let places = unread.entry(&suite.name).or_insert_with(|| {
                    let log = SuiteLog::of(suite, &workspace.model.checks, &home.markers, &home.records);
                    let links = parts[index].unread_links(suite, &log.checks, &|path| disk.read_text(path));
                    links.into_iter().map(|link| link.at).collect()
                });
                if parts[index].enrolls_any(&markers, places) {
                    inputs = None;
                    unnarrowed.insert(Why::UnseenCall);
                }
            }
            let tests = parts[index].count_tests(&markers);
            planned.push(Planned { check, place, index, suite, read_suite, inputs, unnarrowed, tests });
        }
        let floors = floors(&planned);
        let mut computed = Vec::new();
        for Planned { check, place, index, suite, read_suite, inputs, unnarrowed, .. } in &planned {
            let (place, index, suite, read_suite) = (*place, *index, *suite, *read_suite);
            let home = &survey.homes[index];
            let floor = read_suite
                .and_then(|suite| floors.get(suite.name.as_str()))
                .filter(|floor| floor.check == check.id);
            let in_floor = |path: &str| {
                floor.zip(read_suite).is_some_and(|(_, suite)| {
                    parts[index].counted_by_floor(suite, path)
                        // A Check that is not narrowed has every file among its inputs.
                        && !planned
                            .iter()
                            .filter(|other| other.read_suite.is_some_and(|held| held.name == suite.name))
                            .any(|other| other.inputs.as_ref().is_none_or(|inputs| inputs.holds(path)))
                })
            };
            let parts_of = |path: &str| match inputs {
                Some(inputs) if inputs.holds(path) => inputs.parts_of(path),
                Some(_) if in_floor(path) => BTreeSet::from([fingerprint::FLOOR]),
                Some(_) => BTreeSet::new(),
                None => BTreeSet::from([if read_suite.is_some() { fingerprint::OTHER } else { fingerprint::FILES }]),
            };
            let fingerprint = fingerprint::of_check(
                &check.claim,
                &workspace.model.condition_of(check),
                &home.tree.files,
                &parts_of,
                OfSuite {
                    providers: read_suite.map(|_| &providers[index]),
                    suite,
                    floor_of: floor.map(|floor| &floor.checks),
                },
                &home.object_format,
            );
            let evaluation = if place == Place::Unread {
                Evaluation::not_read_here()
            } else {
                let results: Vec<_> = home.records.of_check(&check.id).collect();
                let mut evaluation = Evaluator::new(home.git, &home.tree).evaluate(check, &fingerprint, &results, &parts_of);
                // Whether the file would owe this Check with every folder managed, as its floor or
                // as an input.
                let would_owe = |path: &str| {
                    inputs.as_ref().is_none_or(|inputs| inputs.holds_if_managed(path))
                        || floor.zip(read_suite).is_some_and(|(_, suite)| {
                            parts[index].counted_by_floor(suite, path)
                                && !planned
                                    .iter()
                                    .filter(|other| other.read_suite.is_some_and(|held| held.name == suite.name))
                                    .any(|other| other.inputs.as_ref().is_none_or(|inputs| inputs.holds_if_managed(path)))
                        })
                };
                // Of a suite that is not read, the reason is that of its own area.
                let unread = match suite {
                    Some(suite) if reads[index].failed_areas.contains(&suite.area) => Why::BuilderFailed,
                    _ => Why::NoBuilder,
                };
                for path in &evaluation.files_changed {
                    let reasons = match (read_suite, inputs) {
                        (None, _) => vec![(unread, parts[index].units_holding(path))],
                        (Some(_), None) => unnarrowed.iter().map(|&why| (why, parts[index].units_holding(path))).collect(),
                        (Some(_), Some(inputs)) if inputs.holds(path) => inputs.why(path),
                        (Some(_), Some(_)) => vec![(Why::Floor, parts[index].units_holding(path))],
                    };
                    for (why, units) in reasons {
                        let entry: &mut OwedBy = evaluation.owed_by.entry(why).or_default();
                        entry.files.insert(path.clone());
                        entry.units.extend(units);
                        if why == Why::Fallback {
                            entry.would_owe_if_managed = Some(entry.would_owe_if_managed == Some(true) || would_owe(path));
                        }
                    }
                }
                if evaluation.state == State::Owed && evaluation.detail.is_none() && !survey.is_marked(&check.id) {
                    let suite = survey.suite_of(&check.id).unwrap_or_default();
                    evaluation.detail = Some(format!("no test is marked for this Check in its suite `{suite}`"));
                }
                evaluation
            };
            computed.push((check.id.clone(), fingerprint, evaluation));
        }
        drop(floors);
        drop(planned);
        drop(parts);
        drop(areas);
        drop(providers);
        drop(graphs);
        survey.faults = reads.iter().flat_map(|read| read.faults.iter().cloned()).collect();
        let mut reads = reads.into_iter();
        survey.code = reads.next().unwrap_or_default();
        survey.checkout_code = workspace
            .checkouts
            .iter()
            .zip(reads)
            .zip(built)
            .filter(|&(_, built)| built)
            .map(|((checkout, read), _)| (checkout.repository.as_str(), read))
            .collect();
        for (check, fingerprint, evaluation) in computed {
            survey.fingerprints.insert(check.clone(), fingerprint);
            survey.evaluations.insert(check, evaluation);
        }
        Ok(survey)
    }

    /// Judges each required review. It starts the graph builders that a recorded review needs
    /// and that have not run, and gives what those did wrong.
    pub fn judge_reviews(&mut self) -> Result<Vec<String>, Fault> {
        let (reviews, faults) = standing::judge(self)?;
        self.reviews = reviews;
        Ok(faults)
    }

    pub fn here(&self) -> &Home<'w> {
        &self.homes[0]
    }

    pub fn home(&self, repository: &str) -> Option<&Home<'w>> {
        self.homes.iter().find(|home| home.repository == repository)
    }

    /// The suite the Check's `Suite:` line names.
    pub fn suite_of(&self, check: &str) -> Option<&str> {
        self.workspace.model.check(check)?.suite.as_ref().map(|declared| declared.name.as_str())
    }

    /// Whether a test in the Check's own suite is marked for it. A marker in another suite is
    /// not the Check's test.
    pub fn is_marked(&self, check: &str) -> bool {
        let Some(suite) = self.suite_of(check) else {
            return false;
        };
        self.markers.iter().any(|marker| marker.check == check && marker.suite == suite)
    }

    /// The repository of the suite the Check names, whether or not this worktree reads it.
    pub fn suite_repository_of(&self, check: &str) -> Option<&str> {
        let suite = self.workspace.project.suite(self.suite_of(check)?)?;
        self.workspace.project.area(&suite.area).map(|area| area.repository.as_str())
    }

    /// The repository of the suite the Check names, when this worktree reads it.
    pub fn repository_of(&self, check: &str) -> Option<&str> {
        self.suite_repository_of(check).filter(|repository| self.home(repository).is_some())
    }

    fn home_index_of(&self, check: &str) -> Option<usize> {
        let repository = self.repository_of(check)?;
        self.homes.iter().position(|home| home.repository == repository)
    }

    pub fn place(&self, check: &str) -> Place<'_> {
        match self.repository_of(check) {
            Some(repository) if repository == self.here().repository => Place::Here,
            Some(repository) => Place::Elsewhere(repository),
            None => Place::Unread,
        }
    }
}

/// A Check with what the core can tell of it before any fingerprint is computed.
struct Planned<'w, 's, 'p, 'a> {
    check: &'w Check,
    place: Place<'s>,
    /// The position of the home whose tree the Check is read on.
    index: usize,
    suite: Option<&'w Suite>,
    /// The suite, when it lies in this repository and a graph builder reads it.
    read_suite: Option<&'w Suite>,
    inputs: Option<Inputs<'p, 'a>>,
    /// Why a Check of a read suite has no `inputs`.
    unnarrowed: BTreeSet<Why>,
    tests: usize,
}

/// The floor of one suite: the Check that also owes the files no Check of the suite has among its
/// inputs, and the Checks of the suite.
struct Floor<'w> {
    check: &'w str,
    checks: BTreeSet<&'w str>,
}

/// The floor of each suite that a graph builder reads, by the suite's name. Its Check is the one
/// with the fewest tests, and of those the one whose id sorts first.
fn floors<'w>(planned: &[Planned<'w, '_, '_, '_>]) -> BTreeMap<&'w str, Floor<'w>> {
    let mut suites: BTreeMap<&str, BTreeSet<(usize, &str)>> = BTreeMap::new();
    for check in planned {
        if let Some(suite) = check.read_suite {
            suites.entry(&suite.name).or_default().insert((check.tests, &check.check.id));
        }
    }
    suites
        .into_iter()
        .filter_map(|(suite, checks)| {
            let &(_, check) = checks.first()?;
            Some((suite, Floor { check, checks: checks.into_iter().map(|(_, id)| id).collect() }))
        })
        .collect()
}

fn in_checkout_folder(checkout: &Checkout, mut errors: Vec<ReadingError>) -> Fault {
    for error in &mut errors {
        error.file = format!("{}/{}", checkout.written, error.file);
    }
    Fault::Reading(errors)
}

pub fn checkout_profiles(checkout: &Checkout) -> Result<Vec<StructureProfile>, Fault> {
    let (profiles, errors) = profile::read(&Disk { root: checkout.git.root() }, &checkout.file);
    if errors.is_empty() {
        Ok(profiles)
    } else {
        Err(in_checkout_folder(checkout, errors))
    }
}

/// The builders of a checkout run over its own profiles, and their faults name the checkout.
pub fn read_checkout(workspace: &Workspace, checkout: &Checkout) -> Result<(graph::Read, Vec<StructureProfile>), Fault> {
    let in_checkout = |file: &str| format!("{}/{file}", checkout.written);
    let profiles = checkout_profiles(checkout)?;
    let mut read = graph::read_each(&OfRepository::checkout(workspace, checkout, &profiles)).map_err(|fault| match fault {
        Fault::Reading(errors) => in_checkout_folder(checkout, errors),
        Fault::Builder(message) => Fault::Builder(in_checkout(&message)),
    })?;
    read.faults = read.faults.iter().map(|message| in_checkout(message)).collect();
    Ok((read, profiles))
}

/// The object ids of each structure profile of one repository and of its concern files.
fn profile_ids(profiles: &[StructureProfile], home: &Home) -> Result<BTreeMap<String, Vec<String>>, String> {
    profiles
        .iter()
        .map(|profile| {
            let ids = profile
                .files
                .iter()
                .map(|file| match home.tree.files.get(file) {
                    Some(entry) => Ok(entry.id.clone()),
                    // An ignored file is in no tree, and it judges the code all the same.
                    None => Ok(home.git.hash_files(std::slice::from_ref(file))?.concat()),
                })
                .collect::<Result<Vec<_>, String>>()?;
            Ok((profile.area.clone(), ids))
        })
        .collect()
}

fn clone_marker(marker: &Marker) -> Marker {
    Marker { repository: marker.repository.clone(), suite: marker.suite.clone(), file: marker.file.clone(), line: marker.line, check: marker.check.clone() }
}

fn home<'w>(workspace: &'w Workspace, repository: &'w str, git: &'w Git) -> Result<Home<'w>, String> {
    let tree = Tree::current(git)?;
    let object_format = git.object_format()?;
    let store = Store::new(git.root(), &git.common_dir()?);
    let records = store.read();
    let markers = markers::scan(&Disk { root: git.root() }, &workspace.project, repository, &tree.files);
    Ok(Home { repository, git, tree, object_format, store, records, markers })
}
