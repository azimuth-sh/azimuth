//! `azimuth/repository.toml`, which every repository of a project holds: the name of the
//! repository that holds the model, its own name, and the mounts of its own areas. The names of
//! the areas are declared in the project file of the model repository, so the two files are read
//! apart and checked against each other.

use toml::Table;

use crate::project::{normalize_folder, Place, Project, Reader};
use crate::reading::ReadingError;
use crate::source::Source;

pub const REPOSITORY_FILE: &str = "azimuth/repository.toml";

const KIND: &str = "repository file";

#[derive(Debug)]
pub struct RepositoryFile {
    pub model_repository: String,
    pub name: String,
    pub areas: Vec<MountedArea>,
}

#[derive(Debug)]
pub struct MountedArea {
    pub name: String,
    /// Folders and single files from the root of the repository, without a trailing slash.
    pub mounts: Vec<String>,
    /// The path of the structure profile, as written.
    pub profile: Option<String>,
    pub profile_line: u64,
    pub line: u64,
}

impl RepositoryFile {
    /// Whether this repository is the one that holds the model.
    pub fn is_model(&self) -> bool {
        self.name == self.model_repository
    }

    pub fn area(&self, name: &str) -> Option<&MountedArea> {
        self.areas.iter().find(|area| area.name == name)
    }

    /// The mount of this repository that holds a path, if any.
    pub fn mount_of(&self, path: &str) -> Option<&str> {
        self.areas.iter().flat_map(|area| &area.mounts).map(String::as_str).find(|mount| covers(mount, path))
    }
}

/// Whether a mount holds a path: the mount is the path, a folder above it, or the root.
pub fn covers(mount: &str, path: &str) -> bool {
    mount == "." || path == mount || path.starts_with(&format!("{mount}/"))
}

/// The file of a repository, `None` when the repository holds none.
pub fn read(source: &dyn Source, label: &str) -> Result<Option<RepositoryFile>, Vec<ReadingError>> {
    let Some(text) = source.read_text(REPOSITORY_FILE) else {
        return Ok(None);
    };
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(error) => {
            let line = error.span().map(|span| text[..span.start.min(text.len())].matches('\n').count() as u64 + 1).unwrap_or(1);
            let message = format!("{label} is not valid TOML: {}", error.message());
            return Err(vec![ReadingError::new(KIND, REPOSITORY_FILE, line, message)]);
        }
    };
    let mut reader = Reader::new(&text, KIND, REPOSITORY_FILE, REPOSITORY_FILE);
    let file = reader.repository_file(&table);
    if reader.errors.is_empty() {
        Ok(Some(file))
    } else {
        Err(reader.errors)
    }
}

impl Reader {
    fn repository_file(&mut self, table: &Table) -> RepositoryFile {
        self.refuse_unknown_keys(table, Place::Top, &["model_repository", "name", "area"]);
        let model_repository = self.text(table, Place::Top, "model_repository");
        let name = self.text(table, Place::Top, "name");
        let areas: Vec<MountedArea> = self.entries(table, "area").iter().map(|(index, entry)| self.mounted_area(entry, *index)).collect();
        self.refuse_duplicates("area", areas.iter().map(|area| area.name.as_str()));
        RepositoryFile { model_repository, name, areas }
    }

    fn mounted_area(&mut self, table: &Table, index: usize) -> MountedArea {
        let place = Place::Entry("area", index);
        self.refuse_unknown_keys(table, place, &["name", "mounts", "profile"]);
        let name = self.text(table, place, "name");
        let mounts: Vec<String> = self.texts(table, place, "mounts", true).iter().map(|mount| normalize_folder(mount)).collect();
        let profile = table.contains_key("profile").then(|| self.text(table, place, "profile")).filter(|path| !path.is_empty());
        MountedArea { name, mounts, profile, profile_line: self.line_of(place, Some("profile")), line: self.line_of(place, None) }
    }
}

/// What the project file, read from the model checkout, says against this repository's file.
/// `label` is how a message names the file, such as `azimuth/repository.toml` or a path to the
/// file of another checkout.
pub fn check_against_project(file: &RepositoryFile, project: &Project, label: &str) -> Vec<ReadingError> {
    let error = |line: u64, message: String| ReadingError::new(KIND, REPOSITORY_FILE, line, message);
    let mut errors = Vec::new();
    if project.repository(&file.model_repository).is_none() {
        errors.push(error(
            1,
            format!(
                "{label} of the repository `{}` names the model repository `{}`, which the project file does not declare as a [[repository]]",
                file.name, file.model_repository
            ),
        ));
    }
    if project.repository(&file.name).is_none() {
        errors.push(error(
            1,
            format!(
                "the repository `{}` is not listed in the project file of the model repository `{}`. Add a [[repository]] for it there",
                file.name, file.model_repository
            ),
        ));
    }
    for area in &file.areas {
        if project.area(&area.name).is_none_or(|declared| declared.repository != file.name) {
            errors.push(error(
                area.line,
                format!(
                    "{label} holds the area `{}`, which the project file does not declare for the repository `{}`. Declare it there with repository = \"{}\", or remove it here",
                    area.name, file.name, file.name
                ),
            ));
        }
    }
    for area in project.areas.iter().filter(|area| area.repository == file.name) {
        if file.area(&area.name).is_none() {
            errors.push(error(
                1,
                format!(
                    "the project file declares the area `{}` for the repository `{}`, and {label} has no [[area]] for it. Add one with its mounts",
                    area.name, file.name
                ),
            ));
        }
    }
    errors.extend(overlaps(file, label));
    errors.extend(file.areas.iter().filter_map(|area| profiled_area_error(area, project, label)));
    errors.extend(profiled_resource_errors(file, project, label));
    for suite in project.suites_of(&file.name) {
        let Some(mounted) = file.area(&suite.area) else {
            continue;
        };
        if !mounted.mounts.iter().any(|mount| covers(mount, &suite.path)) {
            errors.push(ReadingError::new(
                "project file",
                crate::project::PROJECT_FILE,
                suite.path_line,
                format!(
                    "the suite `{}` has the path `{}`, which lies outside the mounts of its area `{}` in {label}. Mount it there, or move the suite into the area's mounts",
                    suite.name, suite.path, suite.area
                ),
            ));
        }
    }
    errors
}

/// A profile finds routes and other offers, and at most one component can be the one that offers
/// them. An area that no component lists is a library area.
fn profiled_area_error(area: &MountedArea, project: &Project, label: &str) -> Option<ReadingError> {
    area.profile.as_ref()?;
    let listing: Vec<String> = project
        .components
        .iter()
        .filter(|component| component.areas.contains(&area.name))
        .map(|component| format!("`{}`", component.name))
        .collect();
    if listing.len() < 2 {
        return None;
    }
    let message = format!(
        "the area `{}` has a `profile` in {label}, and the components {} list it. An area with a `profile` belongs to at most one component; take it out of the others",
        area.name,
        listing.join(" and ")
    );
    Some(ReadingError::new(KIND, REPOSITORY_FILE, area.line, message))
}

/// A graph builder reads the code of an area with a profile, so resources of another area's code
/// cannot live there. The entry may stand on an area of any repository.
pub fn profiled_resource_errors(file: &RepositoryFile, project: &Project, label: &str) -> Vec<ReadingError> {
    let mut errors = Vec::new();
    for area in &project.areas {
        for named in area.resources.values().filter(|named| file.area(named).is_some_and(|mounted| mounted.profile.is_some())) {
            let message = format!(
                "the `resources` of the area `{}` name the area `{named}`, which has a `profile` in {label}. Name an area with no structure profile, such as the area of a database",
                area.name
            );
            errors.push(ReadingError::new("project file", crate::project::PROJECT_FILE, area.resources_line, message));
        }
    }
    errors
}

/// Within one repository no folder is mounted twice, and no mount lies inside another.
fn overlaps(file: &RepositoryFile, label: &str) -> Vec<ReadingError> {
    let mounts: Vec<(&str, &MountedArea)> = file.areas.iter().flat_map(|area| area.mounts.iter().map(move |mount| (mount.as_str(), area))).collect();
    let mut errors = Vec::new();
    for (index, (mount, area)) in mounts.iter().enumerate() {
        for (other, other_area) in &mounts[index + 1..] {
            let message = if mount == other {
                format!("{label} mounts `{mount}` twice, in the areas `{}` and `{}`. A folder belongs to one area", area.name, other_area.name)
            } else if covers(mount, other) {
                format!(
                    "{label} mounts `{other}` of the area `{}` inside `{mount}` of the area `{}`. No mount lies inside another",
                    other_area.name, area.name
                )
            } else if covers(other, mount) {
                format!(
                    "{label} mounts `{mount}` of the area `{}` inside `{other}` of the area `{}`. No mount lies inside another",
                    area.name, other_area.name
                )
            } else {
                continue;
            };
            errors.push(ReadingError::new(KIND, REPOSITORY_FILE, other_area.line, message));
        }
    }
    errors
}
