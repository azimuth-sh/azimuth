# Azimuth design

## About this document

This document is the single description of how Azimuth is meant to work. It is the source for the rewrite of the core, the server and the tools.

It describes the target design only. It does not describe today's implementation, and today's contracts do not override it.

**Where the truth lives.** This file is the canonical copy. It was exported from a working document on 2026-11-16, when the rewrite started. Every later change to the design is a change to this file.

**How to read it.** It starts from the foundations and builds up. Each part uses only words defined before it.

**Status of a statement.** Everything here was agreed in discussion unless it carries one of these marks.

| Mark | Meaning |
| --- | --- |
| Later | Agreed as design, but not built in the first version |
| Open | Not decided yet |
| Parked | Set aside on purpose |
| Unmeasured | Depends on a number nobody has measured |

**Examples** use an invented payouts product. An example shows a rule and is never a source.

**What it covers so far.** The adoption ladder, Checks, change tracking, running, lanes, Challenges, results, release and deployment, packages, reviews, the server with its gates, grants and runners, work records, and how a change is written and how it ends. What is still to be discussed is listed under Open points.

## Foundations

Azimuth lets people direct and review software work at the level of intent, and it shows with evidence how far the code matches that intent.

**Azimuth is "an open specification of intent and evidence, with its toolkit".** Its headline is "Evidence that agent-written code meets its intent."

**Azimuth is agent-native, which means three properties that can be tested.**

- **Every output tells an agent what to do next.** Example: a payout Check is owed, and status names it and says how to run it.
- **Every human stop is about intent.** Example: a person is asked who may approve a payout, and is not asked to choose a class name.
- **It is tied to no one agent or vendor.** Example: a team changes its coding agent and keeps its Requirements and Checks.

**The core never needs an agent to run.** Example: CI runs the Checks of the payouts product with no agent.

**One declared structure serves the agent, the merge and the evidence.** A structure profile names the kinds of code a team writes and the rules that code follows. The same profile tells an agent which kind of code to write and where it goes. Structure lint enforces its rules, and inside a managed folder a broken rule stops the merge. Change tracking and reviews use its units to know which code each Requirement owns, so the right Checks are owed and each review reads the right code. Structure is not evidence. It makes evidence precise.

Example: the slice that approves a payout is `Payouts/ApprovePayout.cs`. An agent that adds refunds is told to write a slice `Payouts/RefundPayout.cs`. A Requirement names the unit `slice Payouts/ApprovePayout`, so an edit of that file owes the Checks that reach it, and the Requirement's review reads it.

**"Proven" is a status and not a claim about the code.** A Requirement is proven when each of its Scenarios has a Check, every one of those Checks has a pass that stands for this content, and every review it declares is current. The word says that the evidence asked for exists and is current. It never says that the code is correct, so no text of Azimuth says that Azimuth proves the code.

### Purpose

**The situation.** Agents write the code. People stay responsible for it.

**What responsibility needs.**

- **Control.** People decide what is built and can stop a wrong direction.
- **Understanding.** People can read what the system does at a level above the code.
- **Evidence.** Proof that the code still matches what people read. Without it the higher level drifts away from the code and nobody can tell.

**What Azimuth promises.** At any moment you know what is proven, what is not, and how well. It does not promise that the code is correct. Intent nobody wrote is unprotected, and a Check can be weak.

**Where the speed comes from.** Agents supply it. Azimuth removes the two brakes that would cancel it: people reviewing every line, and verification that takes hours.

**Two properties the higher level must keep.**

- **Small.** There must be less to read than the code.
- **Open downward.** A person can go from a Requirement to a Scenario, a Check and the code.

### Adoption ladder

**Azimuth is adopted one rung at a time.** There are three rungs: core, server and autonomy. Each rung is useful without the rungs above it, and no rung needs a rung above it. The process is not a rung. It is a replaceable layer beside them.

| Rung | What a team gets | Needs |
| --- | --- | --- |
| Core | Requirement status, owed and kept Checks | the CLI only |
| Server | shared records, pages, the merge gate | the core |
| Autonomy | grants, runners, the work log | the server |
| Process (a layer, not a rung) | the default route, shipped as skills | the core only. No rung depends on it |

**The core works with no server.** Results stay in the local store, and each machine computes status from what it holds.

**The core rung records no decision of a person.** Identity begins at the server rung, because only a login on the server tells a person from an agent. On the core rung every actor is a name the machine typed. That is acceptable for Checks and local reviews, which can fool only that machine. It is not acceptable for "a person agreed", so status says "approval: not recorded".

**What a person has on the core rung.** A local diff of the change in terms of Requirements: what was added, changed or removed between two trees. And the merge itself: a protected branch on the git host that only a person can merge stands for the decision, and Azimuth records nothing about it.

**On the core rung Azimuth lets a person see. On the server rung it can also refuse.**

|  | On the core rung | Added by the server rung |
| --- | --- | --- |
| Understand intent | Requirements and Scenarios, and a local diff of what a change did to them | pages |
| Understand realization | roots and choices for each Requirement, and the issues from a local review | shared records with history |
| Understand verification | which Check proves which Scenario, what is owed or kept, loud marks on weak evidence | reference results, stability over many runs |
| Control | lint, a CI job that fails on a failed or owed Check, a person's own merge | recorded approvals, the merge gate, overrules, grants |

**One weakness.** On the core rung an agent can write weak Scenarios and tests that match them, and the status says "proven". Only a person's reading at merge catches that. The core makes that reading cheaper and cannot make it unnecessary.

**The process is a replaceable layer that needs only the core.** The default process is one way to produce the model, and it works with the local store alone. A team chooses on the first rung: the default process, or its own. Any process works that writes the model into `azimuth/capabilities/`, `azimuth/mechanisms/` and `azimuth/patterns/`, the only places Azimuth reads it. A tool that keeps its specs elsewhere, as OpenSpec keeps them in `openspec/specs/`, is not read there. Either way it uses the same three rungs. The rungs read the model and the records. They never read the steps that produced them.

**Why.** An authoring process is adopted in an afternoon, and teams differ in taste there. Evidence is where Azimuth differs from such processes, so evidence must not be locked behind adopting everything else.

**The rule for the design.** A feature sits on the lowest rung where it can work. A design that makes a lower rung need a higher one is a defect.

Example: on the first rung the payouts team marks its component tests and runs them through the CLI. After an edit to `Common/Paging.cs`, `azimuth check show` says which Checks are owed. No server is involved.

**Starting on the core rung takes four steps, and none of them needs an account or a network.**

| Step | What happens |
| --- | --- |
| 1. Install | one file, the CLI. Lint and the reading commands need nothing else. Running tests needs the adapter of the stack, which the stack's own package manager installs |
| 2. `azimuth init` | writes the project file with this repository and one area that covers all of it, lists the test projects that the adapter finds as suites, and creates `.azimuth/` with its own ignore file. The model stays empty |
| 3. First Requirement | a person or an agent writes one Requirement with its `Reason:` line and its Scenarios and runs `azimuth lint`. A team may stop there, as with a spec tool: status shows such a Requirement as not assessed, and nothing fails. Once a Requirement has a Check, or a `Checks:` or `Review:` declaration, status names each of its Scenarios with no Check as a gap. Marking a test and running `azimuth run` and `azimuth status` turns a gap into evidence, one Scenario at a time |
| 4. CI | one job that runs `azimuth run --lane commit`. The lane lints first and fails on a finding that stops the merge, a failed Check or an owed Check. It reads no stored result, so it runs every Check |

`azimuth init` writes only what it cannot get wrong. One area for the whole repository is always true, and a person splits it into real areas later. The area is named after its repository. It never changes a file that exists. It installs no process: the skills of the default process come from a separate command, `azimuth skills install`, for a named agent harness.

The target branch it writes is the remote's default branch as the clone already knows it. With no remote it is the current branch.

**In a repository with neither `azimuth/repository.toml` nor a project file, `azimuth init` starts a project.** It writes `repository.toml` with the repository's own name in both keys and one `[[area]]` that mounts all of the repository, and the project file with this repository, one area for all of it, and its suites. The area in the project file holds its `name` and `repository` only. In a repository that has `azimuth/repository.toml`, plain `azimuth init` refuses, because init never changes a file that exists. A command other than `azimuth init` and `--version` in a repository with neither file stops with status 2 and names both ways out: `azimuth init` to start a project, and `azimuth init --model <folder>` to join one.

In a repository that holds a project file and no `azimuth/repository.toml`, plain `azimuth init` writes only `repository.toml`, with the repository's own name in both keys, and leaves the project file as it is. A project of one repository from before projects of several repositories moves on this way. Lint then refuses its single table `[repository]` and shows the new form. Init copies the mounts that the project file holds for the areas of this repository, and for every area when the project file has the single table `[repository]`, into the new `repository.toml`, as `[[area]]` entries, and lint then refuses `mounts` in the project file and names `repository.toml`.

**`azimuth init --model <folder>` joins a project.** It reads the `repository.toml` of the model checkout in that folder, writes this repository's `repository.toml` and the model's line in `.azimuth/checkouts.toml`, and prints the `[[repository]]`, one `[[area]]` with its `name` and `repository`, and its suites, for a person to add to the project file of the model. The `repository.toml` it writes holds one `[[area]]` that mounts all of this repository. It never edits the model checkout. In a repository that already has `azimuth/repository.toml` it refuses, for the same reason. A folder whose `azimuth/repository.toml` is missing, or that is not the checkout of its own model repository, is refused with status 2, and nothing is written. Init does not ask the model's project file to list this repository, because a person adds it after. The folder goes into `.azimuth/checkouts.toml` as it was given when it is absolute, and otherwise relative to the worktree's root.

Example: in `payouts-cli`, `azimuth init --model ../payouts` writes `azimuth/repository.toml`, which holds an area `payouts-cli` that mounts `["."]`, and `payouts = "../payouts"`. It prints the area `payouts-cli` with `repository = "payouts-cli"`, and the suite of its Cargo package. A person pastes them into `../payouts/azimuth/project.toml` in a change of the model.

After `azimuth init` nothing is visible. No Requirement exists, so `azimuth status` prints one line. Existing code and tests are untouched, and Azimuth says nothing about them.

The cost. Until an input provider is added, almost any edit makes every Check owed. Declaring real areas does not change that, because an area never narrows an input by itself. Areas are declared for what names them: roots, grants, and the providers that later work inside them.

**Going up from the core rung to the server rung takes six steps.**

| Step | What happens |
| --- | --- |
| 1. Declare the server | its address goes into the project's configuration in the repository |
| 2. Sign in | each person runs `azimuth login`. CI gets its own credential |
| 3. First sync | content goes up. Local records go up too and stay what they were: local results and local reviews |
| 4. Reference results | CI runs the owed Checks once under its credential |
| 5. Baseline | one person accepts the model as it stands |
| 6. Turn the gate on | the git host starts to require the server's commit status. This is last, so nobody is blocked halfway |

**The baseline is one decision of one person on a page.** It says: "I accept the model as it stands at this tree as the starting point". The server records it for the content of every Requirement at that tree, for approval and for reviews. Each such Requirement is marked "accepted at adoption", so the weak evidence stays loud. A Requirement leaves the baseline the first time its content changes, and from then on it needs a normal approval and normal reviews. The same record serves a team that adopts Azimuth on an existing system.

**The switch needs no record from the core period.** Records exist only in the local store of the machine that made them, and a store may be gone. The first sync sends whatever each machine still holds, and surviving records are shown beside the baseline.

| Record from the core period | If it is still there | If it is gone |
| --- | --- | --- |
| Check results | go up as local results | nothing is lost. CI runs reference results anyway |
| Local reviews | go up and count as local reviews of that content | the baseline covers the Requirement |
| Work records | go up as history for the work log | the history is lost, and files in open changes show "author unknown" |

**A change to the server's address is class D.** The address is a file in the tree, so an agent could edit it. That cannot break the gate, because only the real server can set the commit status.

**Going down is always possible.** Remove the server's address and the required status on the git host. The CLI keeps working on the local store, and the model is untouched because the repository is its source. The recorded evidence is lost unless it was exported first.

**The boundary of the core rung** follows from the rule that a feature sits on the lowest rung where it can work.

| In the core rung | Not in the core rung |
| --- | --- |
| the model: Requirements, Scenarios, terms, roots, choices | the server and its pages |
| Checks, markers, suites, adapters | reference results and the reference environment as a trust claim |
| fingerprints, owed and kept results | recorded approvals, acceptance, overrules |
| Challenges | the merge gate |
| `azimuth lint`, `azimuth run`, `azimuth check show` | grants, runners, the pages of the work log |
| `azimuth work next`, `begin`, `update` | Checks on a running system, release and deployment status |
| local reviews, with the independence rule on self-reported actors |  |
| work records and authorship chains, kept locally |  |
| the local diff of a change in terms of Requirements |  |
| the outbox, the store and the local step of `azimuth sync` |  |
| the default process, as a layer |  |

**Challenges are in the core rung.** They are the most expensive part to build, and without them the core cannot tell a real test from a lying one.

**Everything about a running system waits for the server rung.**

**The rewrite is delivered rung by rung, with one exception.** Each rung is put to real use on a real project before the next one is built, so mistakes in a lower rung are found before anything stands on them. The exception: the server rung is built after the fourth increment of the core, and increments 5 to 7 follow it. The autonomy rung is not built before increment 7, because a grant that lets a change merge with nobody looking must not exist while nothing attacks the tests.

**The core rung is built in seven increments, and each is put to use on the next piece of real work before the following one is built.**

| Increment | What the core gains | Why then |
| --- | --- | --- |
| 1 | the model, markers, one test adapter, the coarse fingerprint (the claim plus every file of the repository), owed and kept results, facilities, the local lane and a CI job that fails on a failed or owed Check, the class of a change, `Reuse:`, `azimuth lint`, `azimuth run`, the four reading commands, the local store | it is enough for one Requirement, and it already runs the real mechanism in its simplest form. A result cannot exist without a fingerprint, so only the precision waits. Almost any edit makes every Check owed, which is coarse and correct. A second run on an unchanged tree is kept, and going back to earlier content brings the pass back |
| 2 | a second test adapter, for Playwright; time limits for a launch | the next real work needs a browser test. A second runner tests the adapter contract before anything else changes it |
| Before 3: execution contexts | conditions in the model, declared keys and started components, both context libraries and their publication, launches on the sample, reports from hosts inside the test process, and launches through Playwright | the next real work needs Checks with a flag off and Checks with it on. The accepted list of increment 3 waits |
| Before 3: the adapter for `cargo test` | the marker as a doc comment, the adapter `azimuth-cargo` with its build, its listing and one process per marked test, contexts and reads as for xUnit, and its place on the release and in the install script | the next real work is a command-line tool written in Rust whose Checks are marked Rust tests. A third runner tests the adapter contract before increment 3 changes it |
| Before 3: projects of several repositories | the form of the project file for several repositories, `azimuth/repository.toml` in every repository, `.azimuth/checkouts.toml`, areas that split a repository and name their repository, lint of each repository against its own areas, the pin read from the model checkout, `azimuth init --model`, and the CI job of a code repository | a command-line tool written in Rust, kept in a repository of its own, joins a project that Azimuth already tracks as its second repository. It cannot join before the project file can list it |
| Before 3: patterns | `azimuth/patterns/`, `Pattern:` and `Term:` in the model, the assembled Requirement, a pattern's claim in the fingerprint of each Check that takes it, the lint findings of patterns, and patterns in the four reading commands | the next real work moves eight kinds of content to the shape that three kinds already share. Writing the shape once saves reading it eleven times |
| 3 | lint of the file roots in `realization.md`, of the paths and copies of a proposal's sources, and the field of the adapter's report for marked code that enrolls no test | each one costs something before any review exists, and none changes what a test proves |
| 4 | work records, authorship, `azimuth work`, local reviews with their issues and remarks | the review judges whether a test's controls are adequate by reading the test, until steps exist. The first change that edits working code gives a review something to find |
| 5 | the first input provider, the build closure, together with isolation | a second capability exists, so change tracking has something to tell apart. The increment changes one thing, the list of files, so a fault in it is easy to see. Closure cannot see a file read at run time, and isolation is the mechanical test that the list is complete |
| 6 | the structure profile with its structure units and enforcers; the reference graph; ranking | it narrows the list inside one build. It is the largest, and it pays when the model is large |
| 7 | Challenges | they are the most expensive part |

**An increment changes one thing, and one named piece of real work pulls it.** The order puts trust before speed. Increments 2 to 4 change what Azimuth can prove and who looked at it. Increments 5 and 6 change only how much runs again, and the coarse fingerprint is already correct.

**Execution contexts are built and put to use before increment 3.** Its list is accepted and waits. Conditions and started components in the model, the libraries for .NET and Node, their release, launches on Azimuth's sample, reports from hosts inside the test process, and the first real use come first. The first use runs its Checks in a fixture of xUnit tests that hosts the API inside the test process and starts the website, so it waits for those reports. Launches through Playwright follow the first use, also before increment 3. They are pulled by Checks of a website served alone, with a stand-in where the API would be. It proves one Check with a flag off and one with it on, through the real website and API, using the published libraries and adapter, with both components reporting the value applied by Azimuth. Deployment observations and status come with the server rung. Runs that vary unstated keys to find a missing condition come with Challenges; their rules are still open.

The cost. Increment 3 waits although its list was already accepted. A context needs code in the product before its Checks can give results.

Example: the payouts product needs its operator pages to show both an instant payout and one waiting for review. Their Scenarios state opposite values of `payouts.instant`, and execution contexts serve this work before the step library is built.

**The adapter for `cargo test` is built after execution contexts and before increment 3.** A command-line tool written in Rust, in a project that Azimuth already tracks, pulls it. It is the adapter that serves the core and the server once Azimuth comes under Azimuth, so no other adapter for `cargo test` is built. Increment 3 then changes the report of three adapters. Its accepted list gains what the third one needs, by a change that a person accepts when increment 3 starts.

The cost. Increment 3 waits once more, and its accepted list is opened again for one adapter.

**Projects of several repositories are built after the adapter for `cargo test` and before increment 3.** A command-line tool written in Rust, in a repository of its own, joins a project that Azimuth already tracks, and that work pulls this one, as it pulled the adapter for `cargo test`. Areas are split inside a repository in the same change, because one area cannot span several repositories.

The cost. Increment 3 waits once more.

**Patterns are built after projects of several repositories and before increment 3.** The work that pulls them repeats one Requirement in eleven capabilities. What a pattern change owes to reviews waits for increment 4, because nothing records a review before it, and a pattern's own approval waits for the server, as every approval does. Until then a pattern change makes the Checks of its uses owed, and `azimuth change diff` names the uses it reaches.

The cost. Increment 3 waits once more. Before increment 4 a pattern change owes no review, so only the person at the merge reads the uses that the change diff names.

**The server rung is built after increment 4.** A provider only changes which files are on a list, and the server stores fingerprints and never computes them, so it does not need increments 5 and 6. The adoption ladder stays as it is: Challenges remain part of the core rung, and only the build order of the rewrite changes.

The cost. The server stands on a core that still changes three more times, and record kinds for Challenges are added to a running server. Until Challenges exist, a change can pass the gate with tests that prove nothing, unless the review or the person sees it. Requirements of the core rung have no recorded control. Nothing narrows the fingerprint until increment 5, so on the server rung CI saves no time before it.

Example: in the payouts project increment 1 serves the removal of the old import code, 2 the payouts overview page, 3 approval rights, and 4 the sending of a payout. Then the server is built and the first release goes through its gate.

**Steps and controls come with the first running-system Check of the server rung, not in increment 3.** A Check of the core rung runs against a system that its own launch starts, and a test that claims an absence already asserts its positive case beside it, so a broken control fails the test instead of passing it. A probe against a running system can pass because the network or the environment is wrong, and only a control turns that into "inconclusive". The step library, the roles and the outcome are built then, for every adapter the project uses.

The cost. Until then a failed control reads as a failed product, a reviewer finds the controls only by reading the test, and the core cannot count them.

Example: a running-system Check of payouts claims that the operator port is closed from outside. Its control shows that the public port answers from the same place, so a network outage gives "inconclusive" and not a pass.

The default process, as skills, grows with each increment.

The scheduled lane and the referee wait for the server rung. They run kept Checks again in CI, and that only means something with reference results.

Until steps arrive with the server rung, a test has two outcomes only. A test written before them records no steps and counts as one measurement, so it keeps passing or failing as it did. A Check gets a control when its author or its review asks for one. No review is recorded before increment 4, so no review becomes owed again for that.

**The second adapter is the one for Playwright.** The first Requirement that needs it has a Scenario about what a person sees in a browser. A unit runner cannot prove it where a page loads its data on the server, because such a runner does not render that kind of page. A browser run does not have to be end to end: the suite may start only the frontend, with a stand-in where the API would be. A project can then have two Playwright suites with different facilities.

**Increments 1 to 3 record no review.** A Requirement that declares one is shown with that review owed, and the reason says "this version records no reviews". A Requirement that declares none reads "not reviewed", as on every rung. A Requirement may still declare a review. Until increment 4 the review is done outside Azimuth, and status shows it as owed. Adding the declaration in increment 4 is class D.

A review is declared as `Review: required`, in `verification.md`.

**From increment 3 on, lint reads the file roots in `realization.md`, and a file root that names no file is a finding. Nothing else inside the file is read until increment 4.** The rest is prose, and its one reader is the review. A wrong path is different, because it costs something before any review exists: the person who starts reading at the roots starts at nothing, and nobody is told. So the written form of a file root is decided in increment 3. The form of a kind root is decided with the behaviors of increment 4, when its reader exists. The form of a choice stands under What `realization.md` holds. The fragment in the Roots part is an illustration.

Example: two roots of a Requirement about approval rights named `Approvals/AddApprover.cs`, and the file lives in `Approvals/Admin/`. Lint said "no finding", and the author found the error by reading the folder.

The cost. Through increments 1 to 3 no Requirement is reviewed by anything but the person, and a Requirement that declares a review is never quiet.

**In increment 1 the default process is one skill for a change, with four steps and two stops before the merge.**

| Step | What the agent does | Stops for a person? |
| --- | --- | --- |
| 1. Proposal | writes the one page with its five parts | yes. The person reads it |
| 2. Intent | writes the Requirement and its Scenarios, then the Checks, and runs `azimuth lint` | yes. The person reads `azimuth change diff` before any code exists |
| 3. Build | writes the marked tests through a door from the Scenarios, then the code and the tests of one part in isolation, and runs `azimuth run` until it succeeds and `azimuth status` names nothing that a run could settle | no |
| 4. Hand over | runs `azimuth run --lane commit`, then prints `azimuth change diff` and `azimuth status` | yes. The person merges |

**Where the change needs a plan, the Intent stop shows the plan too.** The part "The implementation plan" says when a change needs one. The number of stops stays the same.

**A change of an initiative has no proposal stop.** Its row was agreed in the exploration, so the agent writes the proposal from the row and goes on to the Intent step. The person reads the proposal at the Intent stop, beside the Scenarios. A change with no initiative keeps the stop, because nobody has yet seen that the agent understood the request. A change that joins an initiative after its proposal stop keeps the approval it got there.

The cost. A proposal that misreads its row is found one step later, after its Scenarios are written.

Example: the row `gift-card-payment` of a web shop's initiative names the pricing page. The agent writes the proposal from the row, then the Scenarios, and the person reads both at the Intent stop.

**A change of an initiative whose row turns out to have two outcomes, or a proposal that will not fit on one page, stops before the Intent step.** The agent proposes how to cut the row again, and the exploration opens again for that one row. Before the person agrees, a fresh reader reads the new rows, as after any cut. When the person agrees, the change ends: the agent deletes its folder, and its branch merges without it, so the new rows wait in the map for changes of their own.

The cost. The one stop that a change of an initiative saves comes back for a row that was cut badly.

**The Build ends when a run can settle nothing more.** `azimuth status` may then still name what this machine cannot settle: a review, which this version does not record, a Check that runs only in CI, or a Check that cannot run here. A note that blocks nothing, such as an edited process, may stay too. The agent names what is left at the hand over. A Check that a run here could settle is work of the Build.

On a machine where a Check cannot run, the commit lane fails at the hand over. The agent names that Check and says that the commit lane of CI decides. It repairs nothing for it.

**`realization.md` is written before the last run of the Build.** Every file is an input of a Check, so a file that is written after the run makes its Checks owed again.

**At the end of the Intent step lint may still report two findings, and no other.** A Check that this change adds has no marked test, because its test is written in the Build. A marker names a Check that this change removes, because the marker leaves in the Build. Its test leaves with it only when the test carries no other marker. Both findings are correct, and the order of the steps makes them unavoidable: the person reads the intent before any code exists. Every other finding and every reading error is gone before the stop. The skill names the two, and the agent lists what remains when it stops. Lint itself does not change and knows no step.

The cost. The agent judges which finding belongs to the change, so a wrong marker in another file can hide among the expected ones. It does not reach a merge, because the commit lane lints again at the hand over and fails on any finding.

Example: a change adds the Check `unknown-currency-is-refused`. At the stop of the Intent step lint reports that this Check has no marked test, and the agent says so. The person finds the same id under "Checks added" in the preview of the change.

**A skill says the route and where to stop. It never restates a rule that the CLI checks.** A lint finding itself says what is wrong and what to do. A rule written in two places goes stale in one of them.

Each later increment adds to this skill or adds one more: reviews and work records in increment 4, Challenges in increment 7. An initiative gets a skill of its own for its form: which files it leaves, where they stand, and what `initiative.md`, `decisions.md` and a row of the map hold. The skill for a change reads that form, so the form cannot stay a habit. How to explore is a skill of its own, and the skill for the form says nothing about it.

The cost. There is no separate reviewing agent in increment 1. Between the second stop and the hand over the agent works alone, and the person is the only reader of what it built. That lasts until increment 4.

**`azimuth skills install` writes a skill as tracked files into the repository, one real copy.**

| Question | Answer |
| --- | --- |
| Where is the text? | in the repository, tracked, so a person can read it and a diff shows every edit |
| How do two harnesses see it? | one folder holds the text. For a second harness the command writes a link to it, never a second copy |
| What happens on a CLI upgrade? | the command replaces a file that still equals the text the earlier version shipped. A file the team edited is left alone and named |
| How does it know a file was edited? | each installed file carries one line with the digest of the shipped text it came from |
| Is an edit allowed? | yes. The process is the replaceable layer. Status then says "the process here differs from the default", which blocks nothing |

**The digest line of an installed file uses the scheme `text-1`,** over the file's text without that line. A skill is text that a person edits, like the model, so it is normalized the same way.

The command is `azimuth skills install <harness>`, and the first increment knows the harnesses `claude` and `codex`. The text is always in `.agents/skills/azimuth-change/SKILL.md`. For `claude` the command adds a link at `.claude/skills/azimuth-change`. The digest line is the last line of the file, written `<!-- azimuth text-1:<hex> -->`. The link is relative, so it survives a move of the clone.

The cost. Another harness gets nothing until it is added to the CLI.

**`azimuth skills install <harness>` installs three skills: one for a change, one for the form of an initiative, and one for exploring an initiative.** The skill for an initiative is `azimuth-initiative`. Its text is always in `.agents/skills/azimuth-initiative/SKILL.md`, and for `claude` the command adds a link at `.claude/skills/azimuth-initiative`. The skill for exploring is `azimuth-exploration`, in `.agents/skills/azimuth-exploration/SKILL.md`, with the same kind of link for `claude`. Each file carries its own digest line, so an upgrade replaces each one only when it was not edited.

The cost. The command offers no choice of skills. A team that never makes an initiative still gets both of its skills, which costs two more folders.

Example: a repository on the version before installs again with the new CLI. The command writes `.agents/skills/azimuth-initiative/SKILL.md`, `.agents/skills/azimuth-exploration/SKILL.md` and their links, and replaces the change skill when nobody edited it.

**A change to an installed skill file is class D.** The skill decides where an agent stops for a person, and an agent that edits it could remove its own stops.

The text is not kept inside the CLI and printed on request. Guidance is a file in the tree, so a review can run under the skill as it stands on the target branch, and a team can change one sentence without leaving the default process.

The cost. Upgrading takes two actions in one change: raise the pin, then run the install command again. A team that edited a skill merges the new shipped text by hand.

Open: a skill file that nobody edited and that an earlier version shipped. Status says `process: default` for it, because it asks only whether the file was edited, so a forgotten second action goes unnoticed.

**The core is written in Rust and ships as one file with no runtime.** A team on any stack needs nothing else for lint and status, and both start fast enough to run on every edit. The adapters are separate commands in the language of their stack. The server is written in Rust as well.

**The project file names the exact CLI version the repository uses.**

| Situation | What the CLI does |
| --- | --- |
| Its version equals the pin | works |
| Its version differs | the reading commands and lint work and print a warning. `azimuth run` refuses, and prints the command that installs the pinned version |
| CI | the install script reads the pin from the project file of the model checkout, so CI and developers cannot drift apart |

**The pin stays one line, `cli` in the project file of the model repository. No other repository holds a copy.** In a repository that is not the model repository, the CLI reads the pin from the project file of the model checkout that `.azimuth/checkouts.toml` names. The rules of the table above hold there as in the model repository.

**The command that installs the CLI is one line, and it names no version:** `curl -fsSL https://azimuth.sh/install | sh`. The script takes the version from the pin in the project file of the repository it is run in, or, in a repository that is not the model repository, from the model checkout that `.azimuth/checkouts.toml` names. A developer and a CI job use the same line, and the line does not change with an upgrade. The pin stays the only place that names a version.

The cost. Piping a download into a shell means trusting the host, and the file it installs is the judge. The host name is compiled into the CLI, so moving it takes a new version.

**The install script keeps versions side by side and changes nothing else on the machine.**

| Question | Rule |
| --- | --- |
| Which version | the pin in the project file of the repository it is run in. With no project file, the latest release |
| Where the pin is read | `azimuth/project.toml` at the root of the git repository, also when the script is started in a subfolder |
| Where a code repository's pin is read | at the root of the model checkout that `.azimuth/checkouts.toml` names, also when the script is started in a subfolder |
| A repository with `azimuth/repository.toml` and no project file | the script never takes the latest release. Without the model repository's entry in `.azimuth/checkouts.toml` it stops and prints the line to add, as the CLI does, on standard error, with status 1, as its other refusals do |
| A pin with no release | it stops, names the version and installs nothing |
| A version | starts with a digit and holds only letters, digits, `.`, `+` and `-`. The pin comes from whatever repository a person stands in, so it is untrusted text and never chooses a path |
| The latest release | each release holds a file `VERSION`, and the script reads it at the "latest release" address of the repository. A release is published as a normal release, also while its version says `alpha`, because that address skips a pre-release |
| The files of a release | `azimuth-<version>-<target>` for the targets `aarch64-apple-darwin` and `x86_64-unknown-linux-musl`, then `SHA256SUMS` and `VERSION` |
| The files of the adapter for `cargo test` | `azimuth-cargo-<version>-<target>` for the same targets, with its sum in the same `SHA256SUMS` |
| The files of the Rust graph builder | `azimuth-graph-rust-<version>-<target>` for the same targets, with its sum in the same `SHA256SUMS` |
| Which binary | by system and processor: macOS on arm64, or Linux on x86-64. On anything else it stops and names what is supported |
| The Linux binary | linked statically, so it needs no particular system library |
| The protocol | with the built-in address, only HTTPS, for the request and for redirects. An address from `AZIMUTH_RELEASES` may use any protocol |
| What it verifies | the SHA-256 of the download against the sums file of the same release. On a mismatch it deletes the download and stops |
| A failed install | changes nothing. The link stays where it was, and no partial file is left |
| Two downloads | the script verifies both the CLI and the adapter for `cargo test` before it moves the link. When either fails, the install changes nothing |
| The download of the Rust graph builder | the script verifies it with the other two before it moves the link. When any of the three fails, the install changes nothing |
| A download of the script that is cut off | runs nothing. The whole script is one function that is called on its last line |
| Where it puts the file | `~/.azimuth/versions/<version>/azimuth`, and a link `~/.azimuth/bin/azimuth` that points at the version just asked for |
| Where it puts the adapter | `~/.azimuth/versions/<version>/azimuth-cargo`, beside the CLI of the same version |
| Where it puts the Rust graph builder | `~/.azimuth/versions/<version>/azimuth-graph-rust`, beside the CLI of the same version |
| The PATH | it never edits a shell profile. It prints the line to add |
| In GitHub Actions | the script adds `~/.azimuth/bin` to the path of the job itself, through the file that `GITHUB_PATH` names. That file is the job's own mechanism and no shell profile |
| Running it again | when the version is already there, it only moves the link |
| For tests | the environment variable `AZIMUTH_RELEASES` replaces the address of the releases, and the script prints the address when the variable is set. Nothing else is configurable |

Two repositories on one machine can pin different versions, and each refuses the other's CLI. With both kept, switching is the same line again, with no download.

The cost. Switching is a manual step. And a developer on another system gets a refusal and nothing more. Whoever can set `AZIMUTH_RELEASES` on a machine decides what is installed there, and that person can already replace the binary. And GitHub shows an alpha as its latest release. Every developer adds one line to a shell profile by hand. The script knows one CI product by name, and a job on another one adds the folder itself.

Open: a launcher that reads the pin and picks the version by itself.

**When `azimuth` is not found, the default skill uses `~/.azimuth/bin/azimuth`.** It then tells the person which line is missing in the shell profile. A person adds that line once per machine, and an agent's shell on the same machine starts from the person's profile.

Example: the CI job of `payouts` runs the install line. The script sees `GITHUB_PATH` and appends `~/.azimuth/bin`, and the next step calls `azimuth run --lane commit` by name. On a developer's Mac the printed line goes into `~/.zshrc` once.

Example: the project file of `payouts` pins `0.2.0-alpha.2` and a developer still has `alpha.1`. `azimuth run` refuses, names both versions and prints the line. The developer runs it at the root of `payouts`, and the script installs `alpha.2`. The CI job of `payouts` holds the same line.

Example: in `payouts-cli`, `curl -fsSL https://azimuth.sh/install | sh` reads `payouts = "../payouts"`, finds `cli = "0.3.0"` in `../payouts/azimuth/project.toml`, and installs 0.3.0.

**A release of Azimuth is one workflow, started by a version tag that a person pushes.** It is built after the code of increment 1 and before the first real work, because the project file pins a released CLI.

| Piece | Rule |
| --- | --- |
| Trigger | a version tag. Publishing is a person's act |
| The tag | must equal the version in the code. The workflow stops before it builds when they differ |
| Binaries | built for macOS on arm64 and Linux on x86-64, and attached to a GitHub release with a file of SHA-256 sums. Another target is added when somebody needs it |
| The adapter for `cargo test` | built for the same targets as the CLI, and attached to the same release, with its sum in the same file |
| A missing file | the release script stops and names the file when a binary of the CLI or of the adapter for `cargo test` is missing for a target, and nothing is published |
| The install script | a short shell script in the repository, served at `azimuth.sh/install`. It reads the pin, picks the target, downloads the binary and refuses it when the sum does not match |
| The adapters | packed with the same version by the same workflow and sent to the registry of their stack, except the adapter for `cargo test`, which is a binary on the release. The workflow stores no registry key: it trades its identity for a short-lived one, which the registry calls trusted publishing |
| No registry for the CLI | the CLI is published to no package registry, only as binaries on the release. Its crate is marked as not for publishing, so `cargo publish` refuses it |
| No registry for the adapter for `cargo test` | it is published only as binaries on the release. Its crate is marked as not for publishing, so `cargo publish` refuses it |
| The Rust graph builder | built for the same targets as the CLI, and attached to the same release, with its sum in the same file. Its crate is marked as not for publishing |
| A missing builder | the release script stops and names the file when the binary of the Rust graph builder is missing for a target, and nothing is published |
| Tests | the same repository runs its own tests on every push |

The cost. The sums file sits beside the binaries. It catches a broken download and not somebody who controls the release, because they replace both. GitHub and each registry now hold a part of the judge. With no crate published, `cargo install` is not a way to get the CLI: somebody who wants to build it from source clones the repository. The name `azimuth` on crates.io stays held by the project, with the alphas of the earlier implementation and no new version.

**The workflows run as little foreign code as they can, with as few rights as they can.**

| Rule | What it means |
| --- | --- |
| No new party | an action comes only from a party the release path already trusts: GitHub's own `actions/*`, because GitHub runs the runner and holds the binaries, and `NuGet/login`, because NuGet receives the package. The build is plain `cargo` and `dotnet` with the tools of the runner image, and the release is made with `gh` |
| Pinned by commit | each action is named by its full commit id, with the version in a comment beside it |
| Narrow rights | a workflow grants read access to the contents and nothing else. Only the job that makes the draft release and the job that publishes it may write to the repository, and only a job that sends a package to a registry may ask for the short-lived registry identity. The job that publishes the site may write to Pages and prove its identity to Pages, and nothing else |

**The steps of a release that can run on a developer's machine are scripts in the repository.** The tag check and the assembly of the release files are such scripts, in the folder `release/`. Tests run them, and the workflow only calls them.

**A pushed tag alone publishes nothing.** Every job that makes something public names the environment `release`, and that environment requires the approval of a person in GitHub. A tag can be pushed by anything that holds a person's git credentials, also by an agent, and a pushed package cannot be removed.

**A release stages before it publishes.** Some places take a version without making it public, and others cannot. The workflow does every first phase before it asks for the approval, so a failure there burns no version.

| Place | First phase, which publishes nothing | Made public by |
| --- | --- | --- |
| The GitHub release | a draft with every file attached | the workflow, after the approval |
| npm | a staged version | a person at npm, with a second factor |
| NuGet | none | the push, after the approval |

| Step | What happens |
| --- | --- |
| 1 | the workflow builds and packs everything, makes the draft release and stages the npm package |
| 2 | a person approves in GitHub. The approval is asked for only when step 1 is green |
| 3 | the workflow pushes to NuGet and then publishes the draft, in one job |
| 4 | a person approves the staged version at npm |

**GitHub asks for the approval once for each job, so one job holds everything that follows the approval.** It pushes to NuGet and then publishes the draft, and a person approves once in GitHub.

**A place that cannot stage is pushed last, and its push can be repeated.** That push is the point of no return. When the place refuses it, a person deletes the draft and rejects the staged version, and nothing was published. A push that is run again skips a version that is already there, so a release that failed half way is run again from the failed job and not abandoned.

**The same release path packs and publishes both context libraries with the release's version.** `Azimuth.Context` goes to NuGet beside the .NET adapter and step library. `@azimuth-sh/context` goes to npm beside the Playwright package. Every npm package is staged in step 1 with `latest` and awaits its own approval at npm. Every NuGet package is pushed in step 3, before the draft is published. The workflow keeps its staging-only identity at npm, its one job after GitHub approval, and the rule that a tag is never moved.

**The same release path packs and pushes the .NET graph builder.** `Azimuth.Graph.DotNet` is packed with the release's version and pushed to NuGet in step 3, beside `Azimuth.Xunit`. Like each adapter package, it names its license, the project's site and the source repository, and carries a short readme. Example: the release 0.3.0 pushes `Azimuth.Graph.DotNet` 0.3.0 together with `Azimuth.Xunit` 0.3.0.

**The same release path packs and stages the TypeScript graph builder.** `@azimuth-sh/graph-typescript` is packed with the release's version and staged at npm in step 1, beside `@azimuth-sh/playwright`. Like each adapter package, it names its license, the project's site and the source repository, and carries a short readme. A person makes its first publication at npm before trusted publishing is bound to it. Example: the release 0.3.0 stages `@azimuth-sh/graph-typescript` 0.3.0 together with `@azimuth-sh/playwright` 0.3.0.

**Retries are per package.** At NuGet the retry skips each version already present and pushes each missing package. At npm each package is staged by a job of its own, so a run of the failed jobs stages only the packages that failed. That job reads the package's published version without credentials: one with the packed file's integrity is kept, and a different one stops the release. A version that is not published is staged. The workflow's identity cannot read what is staged, so when npm refuses a version as already staged, the job stops and names it, and a person compares its shasum at npm with the one the job printed, then approves or rejects it. The job does not replace a staged version or publish it itself. A person makes the first publication of `@azimuth-sh/context` at npm, then binds trusted publishing to that existing package, as for every new package under the scope.

The cost. The registries can hold only some packages of a version while a retry or an approval waits. The first npm publication is one more act of the maintainer.

Example: NuGet takes `Azimuth.Context` and refuses the step library. The retry skips the context library and pushes the missing package. The two npm packages keep their staged versions and still wait for approval at npm.

**A fault in the workflow of the tagged commit costs the number.** The workflow is read from the tagged commit, so a job that is run again repeats the fault. A pushed tag is never moved, because git does not update a tag that somebody already fetched. The correction gets the next version, the tag stays without a release, and a person deletes its draft.

Example: the tag `v0.2.0-alpha.3` has no release. Its staging job could not install its npm, and the release is `0.2.0-alpha.4`.

**The rule for a later registry is the same.** A registry that can stage is staged in step 1, and one that cannot is pushed in step 3. In November 2026 npm and Maven Central can stage, PyPI plans to, and NuGet, crates.io and RubyGems cannot.

**The workflow's identity may only stage at npm.** The workflow runs `npm stage publish` and never `npm publish`, and the trusted publisher at npm is set to allow only that. So the workflow alone can never put a version on npm, also when the approval in GitHub is switched off.

**The staged version carries the tag `latest`.** npm refuses a version with a suffix, such as `0.2.0-alpha.3`, when the command names no tag. The step names `latest`, also while the version says alpha, as the GitHub release is the latest normal one. So a person who installs the package without a version gets the newest release. Azimuth's own install line names the exact version and does not depend on the tag.

**The tag at staging needs no right of its own.** The publisher is allowed to stage only, and the version is staged with the tag `latest`.

**Staging already writes to a public log.** npm publishes a signed provenance statement of the staged version before any approval, so the fact that the version was built is public from then on, and the package itself is not.

**The job that stages installs its own npm.** Staging needs npm 11.15.0 or later, and the runner's image ships an older one. The job installs npm at one exact version, at least 11.21.0, which npm names as the first that lets a workflow's identity set a tag. A person raises the version, in a change of its own.

**The install of that npm is rehearsed at every push.** The job installs it into a folder of its own, because the global folder of the runner's image belongs to root and a job runs as an ordinary user. The install is a script in the repository. The staging job runs it, and the Linux job of CI runs it at every push and compares the version it gets, so a fault in it shows at a push and not at a tag.

The cost. A release takes three acts of a person: the tag, the approval in GitHub and the approval at npm. The job that follows the approval holds two rights at once: the identity for the registry and the right to write to the repository. The steps are not one transaction. NuGet can still refuse a push that passed every local test. With two places that cannot stage, one can take the version and the next one refuse it. Nothing makes the person approve at npm only after step 3, and between the steps the places disagree: the binaries are public before the adapter is. The settings live in GitHub and at npm and not in the repository, so no test proves that they are on. And a person approves their own run, so the gates guard against an accident and against an agent, and not against that person.

Unmeasured: whether a staged version expires, and whether a rejected version number can be staged again.

**The compiler is pinned in the repository.** The file `rust-toolchain.toml` names one exact Rust version, with the linter and the two build targets. Every machine and every runner builds with it, so a clean run on one machine is a clean run on the other, and two builds of one tag use one compiler. A person raises the version, in a change of its own.

**The .NET SDK is pinned to a line, not to one version.** The file `global.json` at the root names the lowest accepted version of the 10.0 line and accepts a newer one of that line. The .NET SDK does not download a pinned version by itself, so an exact pin would fail on every machine that lacks it. The adapter is not the judge, and its package is built once per release.

The cost. A pinned action gets no fixes by itself. A person raises the commit id, and that edit is a change to the release path. When the pinned compiler is not on the image of the runner, every job downloads it from the Rust project's servers. The pin goes stale until a person raises it. The .NET SDK still comes from the image of the runner, within the pinned line, so two builds of one tag can pack the adapter with two patch versions. What a workflow does around the scripts is still proven only on GitHub.

**The site is a folder of the repository, published by GitHub Pages.** It holds the landing page and the install script, so the script has one source that anyone can read before running it. The install path then trusts one party, GitHub, which holds the binaries too.

The cost. The source of the landing page is public, and while GitHub is down nobody can install.

**The site is published only by a person's act.** There are two such acts: a version tag, where the site follows the release, and a manual start of the site workflow from `main`. A push to `main` publishes nothing, because `site/install` is the installer, and a merged edit of it must not be live with no person's act.

The cost. The site can lag behind `main`, and a merged fix of the page waits for a person. A third job holds a right beyond reading.

**The landing page is a short introduction and only what a person needs to start.** It is one static file, `site/index.html`, with no script, no tracking and nothing loaded from another host. It is in English.

| Section | Content |
| --- | --- |
| Introduction | what Azimuth is for, in the words of Foundations, and what "proven" means |
| What it looks like | one Requirement of an invented sample, its Check, the marked test, and the output of `azimuth status` before and after a run |
| Status | what exists in this version and what does not exist yet |
| Install | the install line, what the script does and where it writes, the line for the PATH, and what the sums file does not protect against |
| First steps | the first commands, one sentence each |
| More | the source and this document |

**The install line on the page is the line the CLI prints, and the line for the PATH is the line the script prints.** A test compares them, so the page cannot drift from the product at these two places.

**The page promises only what the released version does.** Its Status section names what does not exist yet, and a person reads it again at every release.

The cost. The page shows output of an alpha, and that output changes. Nothing but a person's reading keeps the Status section true.

Open: a signature on the binaries.

**The adapter for `cargo test` reaches a team beside the CLI.** Cargo has no tool manifest inside a repository, so the adapter takes the CLI's pin. It is a binary on the CLI's own release, the install script puts it in the folder of the CLI's version, and the CLI starts it from there. The CLI refuses an adapter whose `--version` differs from its own, and prints the install line. It is the one adapter that goes to no registry. The other candidate was a crate on crates.io: `cargo install` keeps one version per machine, builds from source on every machine and run, and adds a party to the release path.

The cost. Every install carries the adapter, also for a team with no Rust. `cargo install` is not a way to get it.

Open: whether the adapter's own crates are pinned and checked as the core's four are.

**The Rust graph builder reaches a team as the adapter for `cargo test` does.** The install script puts it in the folder of the CLI's version, and the CLI starts it from there. `azimuth-graph-rust --version` prints the version and nothing else. The CLI refuses a builder whose `--version` differs from its own, and prints the install line. Its Linux binary is linked statically as the CLI's is. Example: the CLI 0.3.0 finds no builder in its own folder and refuses a copy of `azimuth-graph-rust` 0.2.0 on the `PATH`, naming the install line.

The pin is exact, not a range, while versions start with 0. Two developers on different versions would write records that the other cannot read.

A range in `cli` is a reading error. The warning under another version is one line on standard error that names the pinned version.

**`azimuth --version` prints the version and nothing else.** It needs no project file, and it prints no warning under another pinned version.

An upgrade is a change to the project file, so it is class D. A new version of the judge is a person's decision, and no grant covers it.

The CLI's version is not part of the fingerprint. The scheme name is. An upgrade makes Checks owed only when it changes how a digest is computed. One exception lasts while the fingerprint is coarse: the pin is a line in the project file, which is a tracked file, so raising it moves the files part and no other part, and every Check is owed once.

The cost. Every upgrade is a change that a person merges, and then every machine installs the new file. A person who works in two repositories with different pins needs two versions on one machine. No version switcher is built for that.

Example: `payouts` already pins its .NET SDK in `global.json` and a dotnet tool in `.config/dotnet-tools.json` with roll forward turned off. The project file gets one more line of the same kind. A change that raises it shows in `azimuth change diff` as class D with "CLI version changed".

**Two costs.** Early work is proven by a weaker core: when Challenges arrive they are owed for every earlier Check, and some of those Checks may turn out weak. And record formats change between increments, which is cheap on the core rung because the local store is shared with nobody and can be emptied.

**Azimuth itself is developed without Azimuth, as plain development with tests.** A verifier must not verify itself while it is unfinished: a fault in change tracking would mark the tests of change tracking as kept. The formats also move at every increment, and the real proof of an increment is its use on real work.

Agents write the core, and plain tests written by the author of the code are the weakness this design names. Four plain habits replace what Azimuth would have enforced.

| Habit | What it replaces |
| --- | --- |
| For each increment, a short list of behaviors taken from this document, which a person reads before the build starts | approval of Scenarios |
| The tests for that list are written from this document by one session, and the code by another | expectations written from intent, before the author sees the code |
| A small sample repository inside Azimuth's tests, on which the CLI runs end to end | Checks through the real entry point |
| The increment is done when the real work it serves is proven with it, and not when its own tests pass | the gate |

**Azimuth comes under Azimuth after the fourth increment of the core and before the server rung is built.** The server holds credentials and decides gates, so it is the part that most deserves proof. The moment stays there although Challenges do not exist yet.

| Reason | What it means |
| --- | --- |
| The judge is never the code being written | the project file pins an exact released CLI. An increment is judged by the CLI of the increment before it, which real work has already proven |
| The fingerprint is still coarse | every file is an input, so nothing can keep a result wrongly. Increments 5 and 6 narrow it, and they are then built under proof |
| Challenges can come later | a Challenge runs against a Check that exists. When increment 7 arrives, the Checks of the server owe their Challenges, like every earlier Check |

**The first changes of the server are judged by a local build of the core, until the core they need is released.** The first real work on the server finds faults in the core, and a release for each fix would stall that work. The maintainer builds the CLI, the graph builders and the packages from the core's branch and installs them from local folders. The server's project file pins the version that this build prints. A fault found in the server's work is fixed on the core's branch and used at once. After the release, the project file pins the released CLI, and the judge is again never the code being written.

The cost. The judge changes during the work. A result recorded under one build may not hold under the next, so after a fix a Check runs again or the local store is emptied. Results recorded before the release are feedback for the work, not evidence about the server.

Example: a run of the server's Checks plans the wrong Checks after an edit of a migration. The fix lands on the core's branch, the maintainer rebuilds the CLI into `~/.azimuth/bin`, and the next run of the server's Checks uses it.

**Nothing is migrated.** The lists of increments 1 to 4 stay lists, and their plain tests keep running. Azimuth's own model starts empty and grows by changes. A behavior of an old list becomes a Requirement only when a change touches it.

The cost. The core and the server need the adapter for `cargo test`, because both are written in Rust. It is built before increment 3 for other real work, and is proven by then. Two ways of working live side by side in one repository until old behaviors are touched. And the server is built before Challenges, so a weak Check of the server is caught only by the Checks part of the review or by a person until increment 7.

Example: increment 5 adds the build closure. It is a change in the Azimuth repository with its own Requirement and Scenarios. Its Checks are marked Rust tests, run through the adapter for `cargo test` under the CLI pinned at increment 4.

Example: for increment 1 the list has lines such as "`azimuth lint` fails when a marker names an unknown Check" and "`azimuth run` records a result in the local store". One session writes tests from them against the sample repository, another writes the code, and the increment is done when the first change in a real project shows its Scenarios proven.

**This document has no rule ids. A behavior quotes the sentence it comes from.**

| Rule | Why |
| --- | --- |
| Each line of a list of behaviors quotes the sentence of this document it comes from | the document stays plain prose, and anyone can search for the quote |
| A plain test fails when a quoted sentence is no longer in the document | an edit of the design shows at once which behaviors must be looked at again |
| A behavior with no sentence to quote is not built | either the document is missing a rule, or the agent invented one |

**The cost.** Rewording a sentence breaks the test even when the meaning is the same, and somebody updates the quote by hand. That forces a look at the behavior every time its source moves.

Example: the list for increment 1 has the line "`azimuth lint` runs no tests", with the quote "It runs no tests and needs no facilities." from the Lint part. If that paragraph is rewritten, the test names this line, and a person decides whether the behavior of lint changed or only its wording.

**The sample repository is a small invented product inside Azimuth's tests.**

| Question | Answer |
| --- | --- |
| Where | the folder `tests/sample/` of Azimuth's repository |
| How a test uses it | it copies the folder to a temporary place, makes it a git repository with one commit, and runs the real `azimuth` binary there |
| Its domain | a library desk that lends books |
| Its model | two capabilities, two Requirements, four Checks |
| Tests of the core | a suite whose tests are plain text files. Each holds its marker as a comment line and its outcome as a line. A small program in Azimuth's test code is the adapter for them |
| Tests of the .NET adapter | one real xUnit project in the sample, run with the real adapter |
| Tests of the adapter for `cargo test` | one small real Cargo package in the sample, run with the real adapter. It needs only Rust, which every machine that builds Azimuth has |

In the text-file suite a test's outcome is a file's content. To make a Check fail, a test of Azimuth edits one line, and that also changes the fingerprint, as a real code change does. Tests of the core then need only Rust. The suite also exercises the comment-line marker, the form for runners without tags.

The real xUnit project stays, because the adapter contract is proven only when a real runner sits behind it. Those tests need the .NET SDK and are slower, so there are few of them.

The cost. Most of Azimuth's own tests never touch a real test runner, so a fault that only shows with real build output is found late, on real work. And an invented domain makes weaker examples than real code.

Example: a test of "a second run on unchanged content runs nothing" copies the sample, commits, runs `azimuth run --json` and expects four Checks passed with status 0. It runs again and expects four kept and no adapter started. Then it changes `outcome: passed` to `outcome: failed` in one text file and runs again. Under the coarse fingerprint that file is an input of every Check, so all four run, and it expects one failed Check, three passed and status 1.

### The words of intent

| Word | Meaning |
| --- | --- |
| Capability | A group of Requirements about one part of the product |
| Mechanism | A group of Requirements that components of the system rely on |
| Requirement | A statement of what must hold |
| Scenario | One concrete case of a Requirement |
| Check | A claim about a Scenario, verified by enrolled tests |

**A Requirement or Scenario may carry `Context:` conditions.** They say under which values of the product's keys it is promised. On a Scenario the condition is one of its givens, and its Checks run under it. A Check states no condition of its own.

**A Scenario takes its Requirement's condition and may add its own.** Repeating the same value changes nothing. Giving an inherited key another value is a lint finding. A Scenario with no `Context:` of its own keeps its Requirement's condition. A Requirement with none, and a Scenario of it with none, are promised everywhere. A behavior promised in several conditions has one Scenario per condition; a condition with no Scenario is a missing case.

**One `Context:` line states one key and one exact value, as `Context: <key>=<value>`.** Spaces and tabs around `=` are ignored. Several keys use several lines under the same heading in `intent.md`. A repeated key with the same normalized value changes nothing. Contradicting lines on one heading are a lint finding, and the affected Checks give no result, "context not applied", until the contradiction is gone. A one-of value is a JSON string, so spaces and `=` inside its quotes are values, not separators. Booleans and numbers are unquoted.

**Conditions compare normalized values of their declared type.** Boolean text is `true` or `false`, without regard to ASCII case, and normalizes to lowercase. A one-of value is decoded from its JSON string, normalized to NFC and compared with the declared strings in NFC, with no case folding. A number uses the JSON decimal notation and is compared as an exact decimal, not a floating-point approximation. Its normalized text has no exponent, no unnecessary leading or fractional trailing zeros, and no decimal point for a whole number; negative zero is `0`. A number that would need more than 1000 added zeros to be written without an exponent is a reading error. No condition states a range. A report's value is text read by the same type rules; a one-of report value is already decoded text.

The cost. A behavior promised with a flag both on and off needs two Scenarios. A Check whose condition leaves out a key it depends on can keep applying after that key changes; only a review catches the missing line until Challenges exist.

Example: the Requirement `payout-is-sent-at-once` carries `Context: payouts.instant=true`. Its Scenario `payout-reaches-the-card` adds `Context: payouts.region="no"`. All its Checks run with both values. Another Scenario with no line of its own still runs with `payouts.instant=true`.

**A Requirement in a capability describes what the system does for somebody outside it, as a whole. It is not cut by component.** A Requirement in a mechanism speaks for the components of the system instead, see Mechanisms.

| Rule | Why |
| --- | --- |
| A Requirement of a capability and its Scenarios speak about the system as somebody outside it meets it: a partner, an admin, an operator, another system | that somebody does not know where the website ends and the API begins. A cut by component repeats the architecture in the model |
| A Requirement names a component boundary only when the promise is made at that boundary to somebody outside it | a security boundary must hold when somebody goes around the component in front of it. A consumer that is not the team's own, or is released apart, was promised the address and the answer |
| A Scenario may have Checks at several doors, in several suites. The claim of each Check says through which door it looks | a Scenario about the whole can look proven while one layer is untested. The Checks part of the review judges whether the Checks together show the Scenario |
| The contract between the team's own components is realization. It is proposed in the plan and kept in `realization.md` when the code follows it and its Requirement's review is required | it can change without any change of what was promised |
| A feature that is built layer by layer keeps its Requirement, and each layer adds Checks | the Requirement does not change when the building does |
| A value stands in a Requirement only when somebody outside relies on it, and then a Check shows that it holds. A value the team may change without breaking anybody stays in configuration, and the Requirement names it without the number | a tuned value in a Requirement makes every tuning a change of intent. A `Context:` condition on it is no way out, because in a deployment tuned to another value the Requirement becomes "Not applicable here" and promises nothing |

**The cost.** A change in which no Requirement's review is required has no plan. In such a change the contract between components is the agent's choice alone, and a person sees it only in the code.

Example: partners are told that they may create 100 payouts a minute, so the Requirement says 100, and its Check makes 100 creations and is refused on the next. Operations tune the limit on balance reads, and partners are told only that reads are limited, so that Requirement says "the configured limit", and its Check may configure a limit of 5.

Example: in the payouts product an admin gives a user the right to approve payouts. The Scenario says that an admin gives the right to a user, and that the user then holds it. Its first Check looks through the API, because no page for an admin exists yet, and its claim says so. When the page is built, a Check in a browser is added to the same Scenario. The address `POST /api/approvers` and its statuses are in the plan. The Requirement `api-admits-only-the-website` below is the other case: its promise is made at the API itself, to whoever goes around the website.

**The written form: a heading with a structure word and an id, free prose under it, and declaration lines.**

In `intent.md`:

```markdown
### Requirement: api-admits-only-the-website
The private API serves `website` and refuses every other caller.
Reason: `website` checks the user's role, and a caller that goes around it would skip that check.

#### Scenario: another-service-is-refused
A caller presents a valid credential that belongs to another service.
The API answers 403 and runs no handler.
```

In `verification.md`:

```markdown
### Requirement: api-admits-only-the-website
Review: required

#### Scenario: another-service-is-refused
- Check: another-service-is-refused
  Suite: api-tests
  The API answers 403 to a valid credential of another service.
```

| Rule | Why |
| --- | --- |
| A heading holds a structure word and an id | the id is the handle, and markers and the other two files name it |
| The text under the heading is free prose, in any language | a person approves meaning, and lint cannot judge it |
| No required Given, When, Then | fixed keywords make every Scenario look complete, including a vague one. Whoever wants that shape writes it as prose |
| A line that starts with a declaration word and a colon is a declaration, wherever it stands under its heading | `Reason:`, `Context:`, `Checks:`, `Review:`, `Focus:`, `Reuse:` and `Suite:` all read the same way. Position cannot carry meaning in Markdown, because blank lines move when a file is formatted |
| `realization.md` and `verification.md` repeat the heading and add their part | each file keeps its one guard |
| Lint reads the structure word, not the heading level | a capability may nest its headings as it likes |

The cost. An id is written in up to three files and in the markers, so a rename touches all of them, and lint names every place that disagrees. Free prose gives lint nothing to check inside a Scenario, so a weak Scenario is caught only by a person's reading.

The Requirement above is an illustration. It declares a review, so its roots stand in `realization.md`.

**Every Requirement has at least one `Reason:` line in `intent.md`, under its statement.** The line says why the system must do what the Requirement says. A Requirement may have several, one line each. A Scenario has none. The line stands inside the Requirement's content, so the person who approves the Requirement approves its reasons, and a changed reason makes the approval owed again. This holds for a Requirement in a capability and in a mechanism.

| Rule | Why |
| --- | --- |
| A Requirement with no `Reason:` line is a lint finding, and the finding stops the merge | the reason is what disappears first, and nobody can read it back out of the code |
| It holds for every Requirement, also one that a change does not touch | the model has one form, and an old Requirement does not stay without a reason |
| A `Reason:` line under a Scenario heading is a lint finding | a reason belongs to the promise, and a Scenario is one case of it |
| A `Reason:` line in `verification.md` or `realization.md` is a lint finding | a reason belongs to a Requirement, and a choice gives its reason in its own words |
| Behavior found in existing code may say `Reason: unknown; the code behaved so when the baseline was taken` | the team says that nobody knows the reason, and a person approves that like any reason |

The cost. Every Requirement needs one more line, and a team that adopts Azimuth on old code writes many unknown reasons. An unknown reason stays visible in the index of reasons, see Views.

Example: `payout-above-the-limit-is-refused` says `Reason: a partner's contract caps the money that leaves in one payout.` A person changes it to `Reason: the bank refuses a transfer above the limit.`, and the approval of the Requirement is owed again.

**`azimuth requirement show` prints the `Reason:` lines under the statement, and `requirement-2` holds them as `reasons`, a list of texts.** For a use, the list holds the pattern's lines first and then the use's own. Example: `azimuth requirement show payout-above-the-limit-is-refused` prints `Reason: a partner's contract caps the money that leaves in one payout.` under the statement, and `reasons` holds `a partner's contract caps the money that leaves in one payout.`

**What the reader does with a word it does not know.**

| Where | Rule |
| --- | --- |
| The project file | a key or a table that the CLI does not know is a reading error |
| A model file | a line that starts with any word other than a declaration word, and a colon, is prose |
| A model file | a line whose first word is one or two letters away from a declaration word is a lint finding |

The declaration words are `Reason`, `Context`, `Checks`, `Review`, `Focus`, `Reuse`, `Pattern` and `Fill`. In a pattern, `Term` is one as well, and its lines stand at the top of `intent.md`, above the first heading. The project file is data, so strictness costs nothing there: a mistyped key must not be ignored silently, because a suite would then run without its proof. The finding guards the dangerous slip in a model file: `Reviw: required` would otherwise become prose, and the Requirement would quietly lose its declared review.

The cost. A sentence of prose cannot start with one of these words and a colon. And the near-miss rule is a heuristic: it catches a slip of the keyboard and misses a wrong word such as `Audit: required`.

### Security rules

**Security rules are Requirements.** Azimuth has no separate kind of intent for security. A security rule takes one of four homes.

- A refused role is a Scenario of the product Requirement it guards. For example, `payout-is-approved-only-by-finance` has a Scenario in which a support agent's approval is refused.
- A promise that several capabilities share is a mechanism's Requirement, such as `only-the-hash-of-an-api-key-is-stored`.
- A convention that code must follow is a structure rule with an enforcer, such as "every endpoint declares an authorization policy".
- The rules of the delivery platform, such as CI, deployment and clusters, live in a project of their own, with its own Requirements and Checks.

### Three vocabularies

| Vocabulary | Words | Who defines it |
| --- | --- | --- |
| Requirements | Capability, Requirement, Scenario, Check | Azimuth, fixed |
| Planning | Suite, launch, lane, claim, tests, apparatus, environment, provider, enforcer | Azimuth, fixed |
| Structure | For example slice, endpoint, shared helper, harness | A structure profile |

**The terms live in one registry file in the Azimuth repository, `docs/terms.toml`, and the vocabulary tables of this document are generated from it.** Clashes with the terms of other projects stay out of the registry. The reason behind a name lives in the `decisions.md` of the initiative that chose it. Example: to change what "lane" means, a person edits the registry, and the tables are generated again.

**A vocabulary table is a table whose first column is "Word" or "Role", or the table under "Three vocabularies".** Each row of a "Word" or "Role" table is one entry of `docs/terms.toml`. An entry holds the word, its meaning, the table it stands in, its vocabulary where it has one, and its example where the table has an example column. It also holds the cell of any other column of its table, such as "Answers" in the table of runners. The table under "Three vocabularies" is built from the vocabularies of the registry. A vocabulary holds its name, its words as the table shows them, and who defines it. Example: the entry for "Suite" holds the meaning "Declared. One test project by default", the table of Suite, launch, adapter, and the vocabulary Planning.

**A test keeps the tables and the registry the same.** It fails when a vocabulary table differs from the registry. Run with `AZIMUTH_WRITE_TERMS=1`, it writes the tables from the registry instead. No command of the CLI reads the registry, because it belongs to Azimuth's own repository. Example: a person edits the meaning of "lane" in `docs/terms.toml`, runs the test once with the variable set, and commits both files.

**Requirements are authored.** A person or agent writes each one, and it is reviewed.

**Structure is derived.** A structure profile defines kinds and their rules. The units are found in the code and are never listed by hand.

**Kinds vary, roles are fixed.** The core does not know what a slice is. A structure profile maps each kind to one of these roles.

| Role | Meaning for planning | Example |
| --- | --- | --- |
| operation | the code of one operation that a caller starts through a door, such as a route handler, a message consumer or a job handler; an input of the Checks whose tests reach it, through its link, or by referencing it from a test or from apparatus | `ApprovePayout`, the handler of `POST /api/payouts/{id}/approve` |
| shared | code that serves units of several capabilities; an input of the Checks whose code part reaches it by reference | the money type that payouts, approvals and limits all use |
| private | code that serves the units of one capability; an input of the Checks whose code part reaches it by reference, as for shared | the approval policy that every payouts slice uses |
| global | code every start or request passes through; an input of every Check whose suite starts its component | the middleware that reads who sent each request |
| setup | code that registers units when the component starts, and may list start tasks; an input of the Checks whose code part holds a unit that it or its start tasks use directly, other than global units | `PayoutsSetup`, which registers the services of the payout slices when `api` starts |
| test | an edit owes the Checks whose markers the test carries | `ApprovePayoutTests` |
| apparatus | code the tests need in order to run; an input of the Checks whose tests reach it; with `measuring = true`, also watched by the review, for its Checks part | a builder of test payouts |
| other | everything that is not code; an edit owes every Check of the suites that use its area | the text of the email that asks for an approval |

For planning, private and shared mean the same. They differ for owned code: owned code follows a reference to a private unit and stops at a shared one.

A start task is work that a setup runs once when the component starts. Example: `PayoutsSetup` lists the loading of payout limits as a start task, so a Check whose code part holds the limits loader owes `PayoutsSetup`.

**`measuring = true` is a flag on a kind of the role apparatus.** It marks apparatus that decides what a test observes. Example: the stand-in for a bank records what `worker` sent to it, so its kind declares `measuring = true`.

A kind should exist only if an enforcer, the planner or a review uses it.

### Project topology

| Word | Meaning |
| --- | --- |
| Project | Everything Azimuth treats as one product. Results are keyed by project |
| Repository | One git repository of the project |
| Area | An ownership namespace, owned by exactly one repository. It holds paths of that repository, or is a namespace inside an external component, or both |
| Model source | The place where the Requirements live |
| Component | Something that runs, made from one or more areas |

**One chain.** A Check belongs to one suite. A suite belongs to one area. An area belongs to one repository. So no rule about repositories is needed.

**A repository plans only the Checks of its own areas.** A Check of another area is listed as living there. It is neither owed nor kept in this plan. `azimuth run --all` is the one way to plan the Checks of other repositories, see "Across repositories".

**Neither an area nor a repository is an input boundary.** Input lists may cross both. See "Across repositories".

**An area is not a structure kind.** Areas are declared ownership. Structure units are derived.

**Something that nobody in the project builds, such as a database, a broker, a cache or a bank, is an external component.** It is declared like any other component, with areas. One external component may have several areas: several databases of one Postgres are several areas of it. Such an area may mount nothing, or mount the files the project keeps for the component. For an external component, those are the files the project keeps for it, such as its settings and how it is deployed. For example, `deploy/redis/redis.conf` tells Redis to drop the least recently used keys when its memory is full.

Example: the payouts project declares a component `postgres` with the area `payouts-db`, and a component `bank` with the area `bank`. The project file declares the area `bank` for the repository `payouts`. The project keeps no file for the bank, so the area `bank` in the `repository.toml` of `payouts` has `mounts = []`. The bank declares no `report`.

**Any area may have `mounts = []`, and no key marks a component as external.** Lint does not ask which components are external. A folder that an area forgot is still found, because its files are in no area. Example: the area `bank` mounts nothing, and an area of `api` could mount nothing by mistake. The files of `api` would then be in no area, and lint would report them.

**A component may declare sides with the optional key `sides` on its `[[component]]` entry.** A component side is a named part of a component, such as `browser` or `server`, whose code reaches the other parts only over a link. A side qualifies a component at a link end, written `website (browser)`. Where a structure profile reads the component, its sides must be among those the profile publishes. The profile publishes the sides that its kinds declare, see Structure profile. A component with no structure profile may have any names. A library area reads no component, so structure lint holds the sides of its kinds against the components that reach its units, see Links.

**A structure profile and its provider stack attach per area.**

Example: in the payouts project the area `deployment` is owned by `payouts-deploy`, the repository that owns the environment, not by the code repository. A Check about what the deployment declares lives there, and that repository plans it.

**An area names its structure profile with `profile` in the `repository.toml` that holds its mounts.** The value is the path of the profile file from the root of that repository, and the file lives there. The profile reads the files under the area's mounts, and the component whose `areas` holds the area. An area with no `profile` has no structure profile. Example: the area `api` of `payouts` has `profile = "azimuth/structure/api.toml"`, and the profile reads the component `api`.

**An area with a `profile` belongs to at most one component.** Two components that list such an area are a reading error, because the profile could not say which component offers the routes it finds. Example: `api` and `worker` both list the area `domain`, which has a `profile`, and every command stops with a reading error that names `domain`.

**An area with a `profile` that no component lists is a library area.** Code of several components may reference it. Its profile reads the files under its mounts and no component. Example: the area `domain` mounts `Payouts.Domain` and has `profile = "azimuth/structure/domain.toml"`. `api` and `worker` both reference `Payouts.Domain`, and neither lists `domain` in its `areas`.

**A component reaches a unit of a library area when code in an area of the component reaches that unit by references.** The references may pass through another library area. A component reaches a library area when it reaches a unit of it. When the graph builder of an area of the component fails, the component reaches every library area. Example: `worker` calls `PayoutSchedule.Next` of `Payouts.Domain`, so `worker` reaches `PayoutSchedule` and the area `domain`. `website` calls nothing in `Payouts.Domain`, so it does not reach `domain`.

**Every file belongs to exactly one area, and areas do not overlap.**

| Rule | What it means |
| --- | --- |
| Every file belongs to an area of its own repository | a file of this repository under no mount of an area that names this repository is a lint finding. A mount of an area of this repository that matches no file in it is a lint finding |
| Areas do not overlap | within one repository no folder is mounted twice, and no mount lies inside another. An overlap in the `repository.toml` that holds the mounts is a reading error. A suite whose `path` lies outside the mounts of its area is a reading error too. Both are found in the repository that holds the mounts |
| A mount is a folder or a single file | the files at the top of a folder can then be placed |

An area's declaration alone says what the area contains. Nothing has to be subtracted, and no area can say "the rest". An area is what a grant names, and a grant lets a change merge with no person looking, so its borders must be exact. A new folder that nobody placed fails lint, and the change that brings it must place it. That is an edit of the areas in `repository.toml`, so class D, and a person sees it.

The cost. The first split is real work: `azimuth init` writes one area that mounts everything, and to add a second area a person replaces that mount with explicit lists and sorts every top folder and every root file once. After that every new top folder and every new root file is a class D change. Folders that have nothing to do with the product need a home too. And the rules do not see a file in the right folder with the wrong role. That takes a rule about the code's structure, which is a structure profile's enforcer.

**Without `--all`, lint checks the files of the repository it runs in, and no others.** The files are the committed ones and the new ones that git does not ignore. A committed file that is deleted in the worktree is not one of them. `azimuth/repository.toml` and the model in `azimuth/` are files of their repository like any other, so they lie under a mount too. Without `--all`, lint never checks the files of another checkout. It reads the mounts of the areas from the `repository.toml` of this repository, and the names of the areas from the project file of its model checkout. `azimuth lint --all` lints, in any repository of the project, this repository and each repository named in `.azimuth/checkouts.toml`, each as its own lint would: its files against its own areas, and its markers against the model. Each finding names its repository. The command ends with status 1 when any repository has a finding that stops the merge. A repository of the project with no entry is skipped, and lint prints it as "not read here". A folder in which no file is placed is reported once, as that folder, and not file by file.

Example: the `website/` folder of `payouts` has, for example, eleven folders at its top. The area `website-server` mounts some paths inside it, and `website-browser` mounts the others. An agent creates `website/services/`. Lint reports it as in no area, so the commit lane fails. The agent adds the folder to `website-browser` in the mounts of `azimuth/repository.toml`, and a person sees that change before it merges.

Example: an agent adds `tools/` to `payouts-cli`. Lint in `payouts-cli` reports it as in no area, so its commit lane fails. In `payouts`, which names `payouts-cli = "../payouts-cli"`, plain `azimuth lint` reports nothing about `tools/`, and `azimuth lint --all` reports "payouts-cli: tools/ is in no area" and ends with status 1. The change adds `tools` to the mounts of the area `cli` in `azimuth/repository.toml` of `payouts-cli`, and a person sees that edit. Nothing changes in `payouts`. When `payouts-cli` later splits `tools/` into an area of its own, the project file in `payouts` gains the name `tools`.

## Checks

A Check states one claim about a Scenario, and it passes only when every enrolled test ran and passed.

### Declaration

**A Check's declaration states the claim and the suite.** It carries no deployment line, no target kind and no list of configuration values.

**`Suite:` names the suite that holds the Check's tests.** It is required, on its own line under the Check: `Suite: <name>`, where the name is a suite of the project file. A Check names its suite so that lint, status and a reader know where its evidence comes from without reading a test, also when its tests live in a checkout that is not read here.

**One optional field: `Reuse:`.** It is described below.

A Check is declared in `verification.md` of its capability, under the Scenario it is about. The declaration is the id, the claim, `Suite:`, and `Reuse:` when present. See Capabilities.

The cost. Every Check carries one more line, and a project that upgrades adds it to every Check it has. The claim says through which door its tests look and does not describe the suite. The suite's `about` says what its tests run against.

Example:

```markdown
- Check: instant-payout-over-the-limit-is-refused
  Suite: api-tests
  Through the API, a payout above the account's limit answers 422 and moves no money.
```

### Markers

**A marker enrolls a test in a Check.** It is valid on a test method, or on a test class, where it means all tests of the class.

**A marker on code that is not a test is a finding of the launch.** The apparatus a test needs is computed and never marked.

**Markers are read twice, by two different means, and the two must agree.**

|  | When | How | Needs |
| --- | --- | --- | --- |
| Markers in source | `azimuth lint`, status, `azimuth change diff` | the core scans the suite's files for the marker's text form | the CLI only |
| Tests in the built suite | every launch | the adapter asks the runner | the adapter and a build |

Lint must not need a build. A runner such as xUnit finds tests and their traits in the compiled assembly, and a build is not something to run on every edit.

The suite's declaration names its marker form, for xUnit the text `[Trait("Check", "<id>")]`. `azimuth init` writes it for runners it knows. The core still knows no language, only the marker's text form.

**When the form ends with `<id>`, the id ends at the first character that is not a letter, a digit or a hyphen.** Nothing in such a form says where the id stops, and the text around a marker belongs to the language: a tag stands in quotes, and a marker in a comment may end a sentence. With a text after `<id>` in the form, the id ends where that text starts. Letters of both cases are read, so a marker with a capital letter is still found and reported as naming no Check.

A form has text before `<id>`. One that starts with `<id>` is a reading error, because nothing would say where a marker begins. The letters and digits of an id are the ASCII ones, so any other character ends it.

Example: a page test carries `tag: '@Check:overview-lists-the-payouts',` and the form is `@Check:<id>`. The id is `overview-lists-the-payouts`, without the quote and the comma.

Lint works from source alone. It finds a marker that names an unknown Check and a Check with no marker. The launch compares the two lists: a marker in source that matches no listed test, or a listed test whose Check id appears nowhere in source, is a finding, and that Check gets no result.

The cost. A marker must be written literally. A trait built from a constant, or a custom attribute that produces the trait, is invisible to the scan. It does not pass silently, because the launch reports a test whose Check id source does not show.

Example: an agent puts a marker on a helper method that is not a test. `azimuth lint` is content, because the id exists. `azimuth run` builds, the runner lists no test with that id, and the Check gets no result with the reason "marker in source matches no test". The CI job fails on the owed Check.

**The core compares the two lists by count.** The core knows no language, so it cannot tell which test a marker line sits on. For each Check id it counts the marker lines in source and the listed tests that carry the id. More marker lines than listed tests means that a marker matches no listed test, and the Check gets no result.

Two limits. A marker on a class enrolls several tests, so it can hide a stray marker for the same id. And the same id on a class and on its one method gives a false alarm, which goes away when the redundant marker is removed.

Open for increment 3: the exact rule belongs to the adapter, which knows the language. It would report each marked piece of code that enrolls no test, as a new field of its report. Lint cannot do this work, because it starts nothing, and an adapter has to build a suite before it can list tests.

Example: the API test project of `payouts` has a folder `Harnesses/` with helper code and no test methods. An agent writes two tests for one Check and puts the marker on one real test and, by mistake, on a harness method. Lint is content, because the id exists. The launch finds two marker lines and one listed test for that id, and the Check gets no result.

**In the commit lane the disagreement is also a finding.** It points at the declaration of the Check in `verification.md`, because a count cannot say which marker matched nothing. The local lane prints no list of findings, so there the Check only gets no result.

Example, with invented numbers: the payouts project has 1,000 marker lines for 140 Checks. 700 of them sit on code that is not a test, all for 25 Checks of the deployment rules.

**A marker is the test runner's own tag. Where a runner has no tags, it is a comment line in the file.** Azimuth ships no package for marking, because the core rung needs the CLI only.

| What runs the test | Marker |
| --- | --- |
| xUnit | `[Trait("Check", "<id>")]` on a test method or a test class |
| `cargo test` | a doc comment `/// Check: <id>` on a test function or a module |
| Jest, Playwright, pytest | the runner's own tag or annotation with the Check id |
| A command: a script, a probe, a policy file | a comment line in the file |

Running a subset needs nothing new. The runner already filters by its own tag, and the adapter passes it the ids of the owed Checks. A tag is a plain string, so a mistyped id is caught by lint as a marker that names an unknown Check. A project may declare another key when `Check` collides with a tag it already uses.

**The other key is the suite's optional `marker_key`, which defaults to `Check`.** Two readers need two things. The core scans source for the marker form and knows no language. The adapter asks the runner by key, and the core sends it the suite's `marker_key` in the request. `azimuth init` writes no `marker_key`.

The form and the key can disagree, and that does not pass silently. The launch finds markers in source that match no listed test, and those Checks get no result. The cost is that lint cannot see a wrong pair, because it does not know what the runner will list.

Example: a team whose tests already carry `[Trait("Check", "smoke")]` writes `marker = '[Trait("Proof", "<id>")]'` and `marker_key = "Proof"` on the suite.

**In Playwright the marker is a tag, `@<marker_key>:<id>`.** It stands on a test or on a `describe` group, and a test may carry several. A tag is one string on one line, so the scan of the core finds it without knowing the language. The runner filters by a tag and names it in its listing, so the adapter asks for nothing else. The other candidate was an annotation. It is an object that may span several lines, and the runner does not filter by it.

The cost. A tag starts with `@`, so the form is not the key and the value that xUnit has, and a person who knows one form has to learn the other.

Example: a page test carries `tag: '@Check:overview-lists-the-payouts'`. Lint finds that text in the file, and the adapter asks the runner for the tests whose tag starts with `@Check:`.

**In Rust the marker is a doc comment, `/// <marker_key>: <id>`.** It stands on a test function, or on a module, where it means every test inside the module and its nested modules. Rust's parser keeps a doc comment on the item it documents, so the adapter parses the files and knows the item each marker stands on. It then works out each test's path from the test target and its `mod` declarations. The other candidates were a plain comment line, which the parser drops, so only line positions could join it to a test, and an attribute from a crate of Azimuth, which every project would have to depend on and pin.

The cost. The adapter follows the module tree to find a path, and that is the hardest part of it.

Example: `/// Check: payout-waits-for-review` stands on `fn holds_a_payout_above_the_limit` in `tests/payouts.rs`. Lint finds that line, and the adapter runs the path `holds_a_payout_above_the_limit` of the test target `payouts`.

Open: whether the adapter follows `#[path]` on a `mod` declaration and modules that a macro generates, or reports a marker there as one it cannot place.

**The word "test" covers anything an adapter can list, run and report on.** A network probe and a scan are tests.

| What it is | What runs it | Kind of Check |
| --- | --- | --- |
| A probe written inside a test runner | that runner | on a running system, with `Reuse: for N days` or `never` |
| A script or a policy file that no runner with tags knows | the command adapter | on the tree or on a running system |
| A job that belongs to the product and runs in production by itself, such as a reconciliation | the product | none. It is not a test. A separate test observes its outcome |

**Azimuth ships one command adapter.** It runs every executable file in its suite's folder that carries a marker. The exit code alone decides the result: 0 is passed, 2 is not run, and any other code is failed. What a file printed is the reason of a result of not run. A probe that needs steps and controls prints them in the step format. One file is one test, so a team that wants finer results writes the probe in a real test runner. The adapter is built when the first piece of real work needs it.

Example: a script in the folder of its suite asks the running payouts API for payouts that were sent without an approval. It exits with 0 when it finds none and with 1 when it finds one. When it cannot reach the API, it prints why and exits with 2.

**Reporting the applied context is an optional adapter capability.** The command adapter has it for files that start the components they test.

**The project file names the command adapter as `adapter = "azimuth command-adapter"`.** The core starts the CLI itself with that verb, so the adapter always has the CLI's version. Its report names the adapter `azimuth-command-adapter`. Example: the suite `probes` of `payouts` says `adapter = "azimuth command-adapter"` and `marker = "# Check: <id>"`.

**The command adapter finds its tests by the suite's marker form, as lint does.** The request gains `marker`, the marker form, beside `marker_key`. The adapter looks in the subfolders of the suite's folder too, because lint reads the markers there. Example: `probes/payouts/unapproved.sh` carries `# Check: no-payout-is-sent-unapproved`, and the adapter lists it as one test.

**A file runs in the suite's folder, with no arguments.** When it exits with 2, what it printed on standard output is the `reason` of its test in the report, and the core puts that reason into the `detail` of the Check. What a file prints on standard error goes to the adapter's standard error. Example: `unapproved.sh` cannot reach the API, prints "the API does not answer" and exits with 2. Its Check is owed with the reason `no result`, and `detail` holds "the API does not answer".

**Each file gets `AZIMUTH_CONTEXT` and `AZIMUTH_READS`, as each test process of the adapter for `cargo test` does.** A file that starts the components it tests writes their reads into that folder. The adapter collects the reads after the last file ends.

**Azimuth never adopts a job that runs on its own timer.** A result counts only if the core produced it in one launch. A Check reads what the job left behind, through the product, and that reading is the test.

Example: suppose a nightly job compares sent payouts with the statement of the bank. The Check is a test that asks the API for the last run and expects "finished within a day, zero differences, more than zero items examined".

**A test without a marker does not exist for Azimuth.**

| Question | Answer |
| --- | --- |
| Does `azimuth run` start it? | no. A launch asks the runner only for the tests of owed Checks |
| Does status mention it? | no. There is no count of unmarked tests and no coverage figure |
| Who runs it? | the team's own test job, exactly as before |
| What if it does not compile? | the launch fails for every Check of that suite, because the suite is built as a whole |

The team's test job stays untouched. Azimuth is added beside it and replaces nothing. A marked test therefore runs twice in CI at first, once in the team's job and once in a launch. A team removes the overlap later with the runner's own filter.

Status states its scope. The quiet line names the number of Requirements, for example "1 Requirement, proven on this machine", so nobody takes a quiet line for "the product is proven".

There is no count of unmarked tests, because such a figure invites a campaign to mark everything. A test becomes a Check when a change gives a Requirement a reason to need it.

The cost. The gap between what Azimuth proves and what the tests cover is invisible in Azimuth. Somebody who wants that picture reads the list of Requirements in the model.

Example: the API test project of `payouts` has, for example, 250 files with test methods. After the first change two tests carry a marker. `azimuth run` starts xUnit for those two, and the team's own workflow keeps running all of them. A failure in an unmarked test fails that workflow and changes nothing in `azimuth status`.

### The parts of a Check

**A Check may be made of parts: a test through a door of the system, and tests of one part in isolation.** All of them carry the marker of the Check, and the Check rule does not change: one failed test fails the Check.

- **A Check is never made only of tests of one part in isolation.** Such a test shows what the part does. It does not show that the system uses the part.
- **The test through a door shows that the part is wired in.** It is needed once for each place where the part is wired, for example once for each operation that has a validator, and not once for a Requirement.
- **The claim says what each part shows.** Its order is fixed: through which door the test looks, what each part shows, and last what is not shown.
- **The parts are one Check and not several.** The claim is one argument with two steps. As separate Checks, the test through the door could be deleted and the Scenario would still show Checks that pass.
- **The test through a door is written before the code.** A test of one part in isolation needs the part and is written after it, from the Scenario and not from the code.

The cost. That the two parts together show the Scenario is a judgment, and no tool makes it. The Checks part of the review does. A reader needs to see the parts, so `azimuth check show` names the tests of a Check.

Example: a Scenario says that an approval right that cannot be is refused. One test sends one malformed right through the API and reads that no right was given. Six isolated tests give the validator a well-formed right, a kind that does not exist, a key of a wrong shape, two holders and no holder. All seven carry the marker `malformed-approver-is-refused`. The isolated tests of another operation had passed while the API answered 500 for it, because its validator never ran. Only a test through the API noticed.

**A journey is one test that goes through several real operations of the system, and it may be a part of several Checks.** It shows what no test of one operation shows: that the operations fit together, for example that one writes what another reads. It carries the marker of every Check that relies on it.

| Rule | Why |
| --- | --- |
| The claim of each such Check names the stretch of the journey that it relies on | a marker says only that the test belongs to the Check, and not which of its steps |
| One failed journey fails every Check that it carries | the Check rule does not change |
| Where one operation can be tested alone, the Check also has a test of that operation alone | a failed journey does not say which operation broke |

The cost. One fault early in a journey shows as several failed Checks. And the journey is run again whenever any of its Checks is owed.

### Steps and roles

**Steps arrive with the first running-system Check of the server rung.** Until then this part describes what comes.

**A test is made of steps, and each step has a role.**

| Role | What it shows |
| --- | --- |
| Measurement | Whether the claim holds |
| Control | That the measurement works at all |

**A library per stack records each step with its role.** The core can then count controls and require them.

**A test has three outcomes.**

| Outcome | When |
| --- | --- |
| Pass | Every step held |
| Fail | A measurement step did not hold |
| Inconclusive | A control step did not hold. The test ends there |

**A step may name the place it runs from.** Places are described under Running.

Example: `Import_routes_are_absent_when_imports_are_off` measures that three routes answer 404 with imports off. Its control shows that the same route answers 200 with imports on. Without the control, a mistyped URL would also pass.

### The Check rule

**The core first checks that the launch applied the Check's condition.** If it did not, the Check has no result, with the reason "context not applied", whatever its tests did. Only then does the core apply this rule to the marked tests of a Check.

| Marked tests | Result |
| --- | --- |
| Any test failed | Fail |
| Otherwise, any test inconclusive, skipped or not run | No result |
| All ran and passed | Pass |

**A package may make passing stricter, never looser.** For example, a report with zero items examined is not a pass.

### Controls at three levels

| The control is about | Shared by | Concept | When it fails |
| --- | --- | --- | --- |
| The place the suite runs from | All Checks of the suite | Facility, proven before the launch | Owed, cannot run here |
| One Check's own measurement | That Check | A step with the role control | No result: inconclusive |
| A package's enforcer | Everyone using the package | The package's own planted cases | The enforcer is not trusted |

**Where a control is mandatory.** A Check on a running system needs at least one control or facility. For other Checks the Checks part of the review judges whether controls are adequate.

### Suites

**A suite is declared.** It is one test project by default. It is split only along groupings the test runner itself knows.

**A Check belongs to exactly one suite, the one its `Suite:` names.** A marker of the Check in any other suite is a lint finding, and the message names both suites. A Check with no marked test in its suite is owed, and status names that suite. A marker in another suite is not its test, so lint also reports the Check as having no marked test.

**A suite may say in `about` what holds for every test in it.** It is prose about what no test can change: what the suite starts and from which build, and what never runs in it. What a test chooses for itself, such as a session, a stand-in's answer, or how it prepares and reads state, stays in the claim. `azimuth check show` prints `about` above the claim of each Check of the suite. `about` is part of the project file, so a change to it is class D, and a person sees when the description of a judge changes. A suite with no `about` prints nothing there.

Example:

```toml
[[suite]]
name = "api-tests"
about = "The API from its build, on a real Postgres. The bank never runs; a stand-in answers in its place."
```

**Evidence from two suites means two Checks under one Scenario.** The Scenario is covered when both have valid results.

**A suite declares no default context.** Azimuth applies only the keys in the Scenario's condition. Every unstated key keeps the value of the component's own sources in the test setup. Differences in unstated keys do not split a Check or decide whether its result applies.

**A suite names under `starts` the real components its tests run against.** A component in its own process and a host built inside the test process both count. A stand-in does not. The core expects the components the condition needs from this declaration, even when the runner's configuration forgets one. Lint names a Check whose condition states a key that no component its suite starts is listed for. A started component with no `report` does not count for this finding.

The cost. A suite can prove a condition through a stand-in for another component; the fidelity of the stand-in stays the suite's concern. The names in `starts` are also in the runner's configuration. A name the suite does not start shows at launch as a missing report. A real component the suite starts without naming it is never read, so its Checks can pass or fail although the condition never reached it.

Example: `website-tests` starts `website` and uses a stand-in for `api`. For `payouts.instant`, listed for both components, it must report only `website`. A suite that starts neither cannot prove that condition.

**A suite joins only the components its `starts` names.** A need on another component reaches a stand-in. Example: a page of `website` calls `GET /api/payouts/{id}`. In `website-tests` that need reaches the stand-in, so an edit of `Payouts/GetPayout` owes no Check of `website-tests`.

**A need on a component that another repository builds reaches no unit, and the Check stays narrowed.** The code of another repository is no input until a build record names it, see Across repositories. Example: a test of `payouts-cli` calls `POST /api/payouts/import` of a started `api`, which `payouts` builds. The need meets no offer in `payouts-cli`, and an edit there that the test does not reach keeps the Check.

**A suite that no graph builder reads is not narrowed among its Checks.** An edit inside its build closure owes every Check of it, with the reason "no builder reads this suite". Where it has no build closure, any edit in its repository does, because an area never narrows an input by itself. Example: the project's graph builders read .NET and TypeScript, and a new suite holds its tests in Python and has no build closure. An edit anywhere in its repository owes every Check of that suite.

**A suite names under `loads` the files its runner loads.** Some files of a suite have no reference from any test: the runner loads them before the tests start. For example, `playwright.config.ts`, a script that starts the website, and a stand-in that answers in place of the API.

**A `loads` entry is a pattern from the root of the repository that the suite's area names,** as the suite's `path` and the mounts are. Example: `loads = ["global.json", "website/tests/stand-ins/**"]`.

**An edit to a file a suite loads owes every Check of that suite, and nothing in the other suites.** For example, an edit to the stand-in that `website-tests` loads owes every Check of `website-tests` and none of `api-tests`. The files a suite loads are part of the other part of every Check of that suite.

**A file that several suites load stands in the `loads` of each of them.** For example, `global.json` pins the SDK for `api-tests` and `worker-tests`, so it stands in the `loads` of both, and an edit to it owes the Checks of each.

**Structure lint reports apparatus that nothing reaches and no suite loads.** Example: a builder of test payouts that no test uses and no suite names under `loads` is reported.

Example: `account-number-cases-agree-in-both-implementations` is marked in `Api.Tests` and in `Worker.Tests`. It becomes two Checks. Both read the same case file, so nothing is lost.

### Reuse

A result is reused by default. The `Reuse:` field on a Check limits that, and it always carries a reason.

**The field is written on one line, as the value, a comma and the reason.**

| Part | Rule |
| --- | --- |
| Form | `Reuse: <value>, <reason>` on one line |
| Value | `never` in the first increment. `for N days` arrives later |
| Reason | the text after the first comma, to the end of the line, without the spaces and tabs around it. Free prose in any language |
| No line at all | the default |
| Reading error | no comma, nothing but spaces and tabs after the comma, or a value the CLI does not know |

There is no fixed word such as "because", since model text may be in any language and a comma works in all of them. The reason stands on the same line, because position cannot carry meaning in Markdown. The reader checks only that a reason exists. Whether it is a good one is for the person who sees the class D change.

The cost. A reason is one line, however long.

| `Reuse:` | A result is valid when |
| --- | --- |
| Default | The fingerprint is equal |
| `for N days` | The fingerprint is equal and the result is younger than N days. Later |
| `never` | It was produced by this run |

**Order of preference.** Name the input, which is exact. Then a time limit, which is wrong for a bounded time at most. Then `never`.

**A `never` result is bound to its run.** It closes the gate of that run. The next run on the same content runs the Check again.

**Making reuse stricter is free. Making it looser always needs a person.** `Reuse:` is a rigor declaration. Removing or loosening it makes the change class D, like removing a review declaration, so no grant covers it and a person sees it on the change page. This holds whether or not the Requirement's review is required, because on the fast path no review guards `verification.md`. On the core rung the local diff of the change says "rigor lowered", and the person's merge stands for it.

**"Rigor lowered" covers every rigor declaration that a change removes.** A removed `Reuse:` line counts, and so does a removed `Checks: required` or `Review: required`. A lower count of reviewers loosens a declaration and counts too. A removed `Focus:` line counts as well, because the review no longer has to answer its question. Class D alone does not tell the person, because every edit of `intent.md` is class D, and a deleted review would hide among edits of text.

In `change-2`, `rigor_lowered` is a list with one entry for each removed or loosened declaration. An entry holds its `kind`, which is `reuse`, `checks`, `review`, `reviewers` or `focus`, and the `check` or the `requirement` that lost it. The kind `reviewers` means that the count of reviewers went down while the review stays required. Example: a change turns `Review: required, 2 reviewers` into `Review: required`, and the entry holds `reviewers` and the Requirement's id. The kind `focus` means that a `Focus:` line was removed, and the entry holds the Requirement's id. A Requirement or a Check that the change removes whole is on its removed list and is not counted here.

A declaration removed from the top of a capability gives one entry for each Requirement whose required evidence goes down. The change compares what each Requirement requires before and after, from every level: under the Requirement, at the top of its capability or mechanism or of a capability above, and from its pattern. Example: a change deletes `Checks: required` from the top of `payouts/verification.md`, above three Requirements, and `rigor_lowered` holds three entries of the kind `checks`. A change that moves that line under each of the three Requirements lowers nothing and adds no entry.

A Check that moves to another suite is not "rigor lowered", because the core cannot rank suites. `azimuth change diff` names it with both suites, and the review or the person judges it.

Example: the Requirement `payout-is-approved-only-by-finance` has `Review: required`. An agent rewrites one of its Scenarios and deletes that line in the same change. `azimuth change diff` prints class D, one Scenario changed, and a line that says the Requirement lost its review.

Example: the image of the payouts `api` is built from the moving tag `mcr.microsoft.com/dotnet/aspnet:10.0`. Either the launch resolves the tag to a digest and adds it to the fingerprint, or the Check says `Reuse: never` with its reason:

```markdown
- Check: api-image-starts
  Suite: api-image
  The built image answers on its health route.
  Reuse: never, the base image tag moves and the launch does not pin it
```

### Two situations

| Situation | What stands for the subject |
| --- | --- |
| The run creates what it examines | The files the run builds from |
| The thing exists on its own | Its identity: an image digest, or a deployment |

The situation is computed from what the Check examines. It is not declared.

### Formal verification

Azimuth supports formal verification with its existing rules. A proof is a test: an adapter lists it, runs it and reports on it, and a marker enrolls it in a Check. For example, a Kani harness marked `/// Check: parts-add-up-to-the-amount` is one test of a proof suite. A proof that is neither proved nor refuted, such as a timeout, is inconclusive, and the Check has no result (see The Check rule). Bounds and assumptions that weaken a pass are shown next to it (see Marks that weaken a pass). Under a Scenario of a capability, a proof counts as a part in isolation, so the Check also needs a test through a door (see The parts of a Check). Postponed: a `Bounds:` line, a model proof that is tied to the code, ranges stated in Scenarios, solver versions, and sampled property-based testing.

Azimuth encourages proofs through the gap it shows, not by naming a tool. Status shows how strong each pass is, including the marks that weaken it, such as a sampled input range. A team that wants a stronger pass chooses a proof and a tool for it, and an adapter for that tool makes the proof a test like any other.

The first proof suite is a Kani suite on Azimuth's own Rust core.

## Change tracking

For each Check, planning asks one question: is its last result still true for the code as it is now?

### Validity

**A result is valid when it is a verified pass with a fingerprint equal to the current one.**

**Validity follows content, not commits.** Going back to earlier content brings the earlier pass back.

**Three computed words.**

| Word | Meaning |
| --- | --- |
| Required | Every Check |
| Kept | Required, with a valid result |
| Owed | Required, with no valid result |

These are the same in every lane. There is no baseline and no stored list of pending work.

### Inputs

An input is anything that can change a Check's result.

| Kind | Examples |
| --- | --- |
| Claim | The Check's claim text and its effective condition |
| Source | Test files, product code, configuration and data files |
| Environment | The machine image and tool versions of the run |
| Artifact digest | A built thing the tests start or read: a container image, a package, a binary |
| Versioned outside knowledge | The version of a vulnerability database |
| Uncontrolled | Time, a live outside service. These cannot be named, so `Reuse:` handles them |

**The suite's list is the outer boundary.** It is the build closure plus runtime files listed by hand.

**A Check's list is cut from the suite's list.** It is the Check's code part, see The code part, plus the files that are not units, see Files that are not units.

**Without a structure profile, a suite stays at build closure.**

### The code part

**The core computes each Check's code part from the facts of the graph builder.** It holds these:

- global code and what it uses;
- what the Check's tests reach by needs and direct references;
- the tests and their apparatus;
- the database schema;
- other files, see Files that are not units.

A setup joins as the roles table says.

**A start task is a unit of the role setup that another setup references.** Example: `PayoutsSetup` registers `PayoutLimitSeeder`, a unit of the role setup, as `ISeeder`, so the seeder is a start task of `PayoutsSetup`.

**A setup that joins a Check brings itself and its start tasks, and not the rest of what they use.** What they use directly decides which Checks they join. Example: a Check of `ApprovePayout` holds a service that `PayoutsSetup` registers, so it holds `PayoutsSetup`. It does not hold `Payouts/RefundPayout`, whose services `PayoutsSetup` registers too.

Example: a test of `ApprovePayout` needs the route `POST /api/payouts/{id}/approve`. The slice `Payouts/ApprovePayout` and the approval policy that it references join the code part. So does the middleware that reads who sent each request, which is global. The slice `Payouts/RefundPayout` does not join.

**The core finds the tests of a Check by the lines of its markers.** A marker belongs to the test whose lines in the graph hold it, from its first attribute or doc comment to its end. A marker that no test holds, such as one on a test class or on a Rust module, belongs to every test of the unit that holds it. What a test unit references outside its tests, such as a class fixture, belongs to every test of the unit. Example: the marker of a Check of `ApprovePayout` stands on the method `ApprovesAPendingPayout`, so only what that method reaches joins the code part of the Check. A class fixture of its test class that starts the stand-in for the bank joins the Checks of every test of the class.

**Global code and what it uses join every Check whose suite starts its component.** Example: the middleware reads the list of sessions through a shared helper. An edit of the helper owes every Check that starts `api`.

**Global code of a library area and what it uses join every Check whose suite starts a component that reaches the library.** A library area has no component of its own, so the components that reach it take its place. Example: `Payouts.Domain` holds `PayoutClock`, which `api` and `worker` run at every start, and its kind has the role global. `api` and `worker` reach `domain`. An edit of `PayoutClock` owes every Check of `api-tests` and of `worker-tests`, and no Check of a suite that starts only `website`.

**The closure from global code stops at a unit of the role setup.** A setup joins a Check by its own rule, see the roles table. Without the stop, a setup that start-up calls would bring everything it registers into every Check. Example: `Program.cs` calls `PayoutsSetup.AddPayouts`, and `PayoutsSetup` registers the services of every payout slice. An edit of `PayoutsSetup` owes the Checks whose code part holds a unit that it uses directly, and not every Check that starts `api`.

**A reference reaches into another area.** Where code of one area references code in a file of another area, the graph builder reports the place where that code is declared, with `to_file` and `to_line` in place of `to`. The core reaches each unit of the other area whose lines in `to_file` hold `to_line`. The components of the two areas do not matter. A plain reference exists only where both pieces of code are built into one program, and a call between programs is a link. Example: `api` and `worker` both reference the library `Payouts.Domain`, whose area `domain` is a library area. Only `worker` calls `PayoutSchedule.Next`. A Check of `worker-tests` whose code part holds the caller holds `PayoutSchedule` too, and structure lint does not report `PayoutSchedule` as unreached code.

**Code references only areas of its own component and library areas.** Structure lint reports a unit of a code role that references a unit in an area of a component to which the unit's own area does not belong. A library area belongs to no component, so every reference from its code into an area of a component is a finding: a library depends on no component. The finding names both areas and the referenced unit, and inside a managed folder it stops the merge. Tests and apparatus may reference another component, because a test may start several components in its process. Code that two components share belongs in a library area. Example: the project file lists `domain` in the `areas` of `api`, and `worker` calls `PayoutSchedule.Next`. Structure lint reports the call in `worker` and names the areas `worker` and `domain` and the unit `PayoutSchedule`. Taking `domain` out of the `areas` of `api` makes it a library area, and the finding goes. If `PayoutSchedule` then called `ApprovalPolicy` of `api`, structure lint would report that call and name the areas `domain` and `api`.

**A reference into a file that no graph covers reaches no unit.** No graph covers a file when no structure profile reads its area, when the builder of its area failed, or when that builder could not read the file. An edit of such a file also counts as an edit of the unit that references it. Example: the area `payouts-scripts` has no structure profile and builds no component, and a unit of `worker` references a helper in it. Today an edit of the helper owes every Check of `payouts`, because every suite uses an area that builds no component. Once a graph builder reports the areas that a suite's wiring runs, the reference keeps the Checks whose code part holds that unit of `worker` owed.

**A rule of the form `reference` reads only the references between units of its own area.** Its `from` and `to` name kinds of its own structure profile. The core rules read the references across areas too. Example: a unit of `worker` calls the slice `Payouts/ApprovePayout` of `api`. The core rule reports it, because only tests, apparatus and global units reference an operation.

**For reach, a call through an interface counts as a reference to each implementation of the called member.** The graph builder reports each implementation with its members. They are the members of the interface that the implementation implements or overrides, and the members of the interface whose own code calls one of them. A base class counts as an interface here. An implementation with no such member is not listed. Example: `PayoutRuleEvaluator` calls `IPayoutRule.Check`, and five rules implement `Check`. A Check whose code part holds the evaluator holds the five rules too, also when `PayoutsSetup` finds the rules by scanning and names none of them.

**An implementation of an interface in another area names the place of the interface.** The builder writes `interface_file` and `interface_line` in place of `interface`. The core counts the implementation for each unit of the other area whose lines in `interface_file` hold `interface_line`. A type argument of another area under `reached_with` is written the same way, as a file and a line. Example: `worker` holds `NightlyCutoffRule`, which implements `IPayoutRule` of `Payouts.Domain`. A Check whose code part holds `PayoutRuleEvaluator` holds `NightlyCutoffRule` too. That holds also for a Check of `api`, which never runs `NightlyCutoffRule`, so it errs toward owing more.

**For rules, an implementation is not a reference.** The core rule and the rules of the form `reference` read only the references that the builder reports. Example: the slice `Payouts/ApprovePayout` implements `IEndpoint`, which is shared code. `IEndpoint` does not reference the slice, so the core rule reports nothing.

**A reference that names only an interface reaches no implementation.** Such a reference names the interface as a parameter type, a base type or a registration, and calls no member. Example: `MaxAmountRule` names `IPayoutRule` as its base type. A Check that reaches `MaxAmountRule` reaches `IPayoutRule`, and not the other four rules.

**A call reaches only the implementations that list the called member.** Example: every entity of `api` derives from `Entity`, and the code that saves changes sets `Entity.UpdatedAt`. No entity overrides `UpdatedAt`, so that code does not reach every entity.

**The core does not follow the implementations of a discovery interface.** Example: `Program.cs` finds every slice through `IEndpoint`. The slices do not become part of global code for that.

**The closure from global code does not follow a reference that registers an offer.** The graph builder reads an offer at the call that registers a handler for an address. The unit of the handler offers it, and the reference to the handler is a registering reference. Example: in a Rust service built on axum, `src/lib.rs` calls `.route("/api/payouts/{id}/approve", post(payouts::approve_payout::handle))`. The unit `payouts/approve_payout` offers `POST /api/payouts/{id}/approve`, and an edit of it does not owe every Check that starts the service.

**A call that adds the routes of another unit under a prefix registers that unit too.** Example: `src/lib.rs` calls `.nest("/api/refunds", refunds::routes())`. The router `refunds` offers nothing itself, its handlers offer the routes under `/api/refunds`, and global code does not reach the router through the call.

**With `routes = "axum"`, the Rust graph builder reads the routes of a `Router`.** `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler. `.nest` adds the routes of a function of the workspace under a prefix, and `.merge` adds them with no prefix. `route_service`, `fallback` and `nest_service` give no offer, so a need for their addresses meets no offer. Example: `.route("/api/payouts", get(list).post(create))` gives the offers `GET /api/payouts` at `list` and `POST /api/payouts` at `create`.

**The .NET graph builder reads the routes of minimal APIs.** `MapGet`, `MapPost`, `MapPut`, `MapPatch` and `MapDelete` give one offer each, and `MapMethods` gives one for each method that it lists. `MapGroup` puts its prefix before the routes that are mapped on the group, also in a method of its own area that the group is passed to. A constraint on a parameter, such as `:guid` in `{id:guid}`, is not part of the address. Controllers, `MapFallback` and catch-all parameters give no offer, so a need for their addresses meets no offer. Example: `Payouts/ApprovePayout.cs` calls `app.MapPost("/api/payouts/{id:guid}/approve", Handle)`, and the slice offers `POST /api/payouts/{id}/approve`.

**A handler in another area gives no offer.** The builder cannot name the unit of such a handler, so a need for its address meets no offer and its Check stays unnarrowed. The reference to the handler still registers it, with `to_file` and `to_line`. Example: `api` maps `GET /api/payouts/schedule` to a handler in `Payouts.Domain`, which lies in another area. The builder of `api` gives no offer for that route.

**An area of no component offers nothing.** The core puts the component in front of the address of an offer, and a library area has no component. Its graph builder may still find an offer there, such as a route that the library maps to a handler of its own. Structure lint reports each such offer at its file and line, and the core drops it, so no link and no printed offer holds it. A need for its address meets no offer, so the need's Check stays unnarrowed. Example: `Payouts.Domain` holds `MapSchedule`, which maps `GET /api/payouts/schedule` to `ScheduleHandler.Get` of `Payouts.Domain`, and `api` calls `MapSchedule`. The builder of `domain` finds the offer, and structure lint reports it. A test of `api-tests` that calls `GET /api/payouts/schedule` stays unnarrowed.

**A registering reference still counts as a use for the role setup.** Example: the router `refunds` is a unit of the role setup. An edit of it owes the Checks whose code part holds one of its handlers.

**The core does not follow an interface to a unit whose kind declares `reached_with`.** That unit is reached through the type argument of its interface. Example: `PayoutEvents` calls `IPayoutEventHandler<T>.Handle` for every event, and the kind `event-handler` declares `reached_with = "T"`. `NotifyFinance` implements `IPayoutEventHandler<PayoutApproved>`, so a Check whose code part holds `PayoutApproved` holds `NotifyFinance`. A Check that holds only `PayoutEvents` does not hold every handler.

**An interface of a code role reaches no implementation of the role test or apparatus.** Example: `FakeBank` in `tests/Api.Tests` implements `IBankClient`. A Check whose code part holds `IBankClient` does not hold `FakeBank` for that. A test reaches `FakeBank` through the harness that registers it.

**A graph builder reports only the implementations that the code declares.** It never matches a type to an interface by its shape. Example: in `website`, a class that declares `implements PayoutSource` is an implementation of `PayoutSource`. An object with the same members and no `implements` is not one. The code that uses it reaches it through the import of the module that creates it.

**The database schema is one unit: all migrations together.** It is an input of every Check that starts the API. Example: a new migration adds a column to the payouts table. It owes every Check that starts `api`, also a Check whose test never reads a payout.

**A kind of the role global may declare `schema = true`.** Its units together are the database schema of their component. In a library area they are the database schema of each component that reaches the library. An edit of one of them gives the reason schema. `schema = true` on a kind of another role is a reading error. Example: the kind `migration` of the payouts `api` matches the files under `Migrations/`, has the role global and declares `schema = true`.

**A suite that does not start the component of the schema owes it only through its code part or its `loads`.** Example: `worker-tests` starts `worker`, which uses the database of `api`. A new migration owes its Checks only when the suite names the migrations under `loads`.

**The schema of a library area joins every Check whose suite starts a component that reaches the library.** It is global code of the library, so the rule for global code of a library area covers it. Example: the library `Payouts.Data` lies in the area `data`, which no component lists. Its kind `migration` has the role global and declares `schema = true`. `api` and `worker` both reference `PayoutsDbContext` of `Payouts.Data`, so both reach `data`. A new migration owes every Check of `api-tests` and of `worker-tests`. Unlike migrations in an area of `api`, which `worker-tests` owes only through `loads`, these join its Checks because `worker` reaches `data`.

**A Check is not narrowed when the core cannot tell what its tests reach.** That happens when a test has a route that the builder could not read, when a test needs a route that no unit offers, when the harness log holds a link that no need finder read from a test or from what it reaches, or when the builder failed. Such a Check is owed by every edit, and the reason says which case it is. Example: a test of `ApprovePayout` builds its URL from a variable that the builder cannot read. An edit of `RefundPayout` then owes that Check too.

**A Check is not narrowed either when one of its markers enrolls no test that the graph holds.** That happens when the builder could not read the file of the marker, or when the builder does not read files of its language. Such a Check is owed by every edit, with the reason `unnarrowed, unread test`. Example: a test module of `payouts-cli` calls a macro that rust-analyzer did not expand, so the builder names the file as unreadable. The Checks marked in that file are owed by every edit, and the other Checks of the suite stay narrowed.

**A need with no offer, or an unread call, in code that a test reaches leaves the Check unnarrowed too.** The core cannot tell what such a call reaches, as for a call in the test itself, and the reason is the same. A need on a component that the suite does not start still reaches a stand-in. Example: a browser test of `website-e2e` opens the page of one payout, and the page calls `GET /api/payouts/{id}/history`, which no unit of `api` offers. Every edit owes the Checks of that test.

**A graph builder reads a suite when its graph holds a test under the suite's `path`.** When the builder of the area that holds the suite fails, the Checks of the suite take the reason `unnarrowed, builder failed`. Example: the graph of `api` holds the tests under `tests/Api.Tests`, so the builder of `api` reads `api-tests`.

### Addresses and needs

**An address names a component, a method and a path**, such as `api: GET /api/payouts/{id}`. How a need meets an offer is said under Links.

**The graph builder reads the method and the path from the call.** A `[[need]]` entry of the structure profile says which component the call reaches.

**A call names its method when the name of the called function starts with it as a word.** The method is GET, POST, PUT, PATCH, DELETE, HEAD or OPTIONS, in any case, and the word ends where the name ends or the next word starts. Example: `PostAsJsonAsync` and `post` name POST, and `GetFromJsonAsync` names GET. `SendAsync` and `GotoAsync` name no method, so such a call takes the `verb` of its entry or is unread.

**A `[[need]]` entry picks out calls by their receiver type, function name, client name, base or host.** The component that those calls reach comes from the wiring: the setting that holds the base and the code that starts the components and fills that setting. Where the wiring lies outside the repository, or no graph builder reads it, the entry names the component itself. For example, an entry picks out `factory.CreateClient("bank")` by its client name, and another picks out `new Uri(WebsiteUrl, "sitemap.xml")` by its base. An entry has a `name`. It may declare `kind`, the link kind of its needs, and the default is route. For example, an entry for the gRPC calls of `website` declares `kind = "grpc"`.

**The first wiring reader is for .NET Aspire orchestration.** Alpha.14 builds it. Example: `website` calls `api` through a client that joins each path to a base, and the base comes from the setting `API_URL`. The AppHost starts `api` and `website` and fills `API_URL` with the address of `api`. A `[[need]]` entry picks out the calls by that base and names no component. The wiring reader reads the AppHost, so a call of `/api/payouts/{id}` with GET gives the need `api: GET /api/payouts/{id}`.

**The Aspire wiring reader reads an AppHost project of the solution.** The AppHost may lie in another area. Each project that `AddProject` starts is the component whose area holds the project's folder. `WithEnvironment` fills a setting of a started project with the address of another. A base holds a setting when the code that sets the base reads the setting, as a `[[resource]]` entry of the kind `setting` with `edge = "uses"` picks it out. An edit of the AppHost takes a full pass, because the needs of other files depend on it. Example: `worker` sets `ApiUrl` from `GetValue<Uri>("API_URL")`, and the AppHost calls `WithEnvironment("API_URL", api.GetEndpoint("http"))` on `worker`. A call of `new Uri(ApiUrl, "/api/payouts/42")` then gives the need `api: GET /api/payouts/42`.

**A project that the AppHost starts and whose folder lies in a library area is a finding of structure lint.** A project that runs is a component, and a library area belongs to no component. The finding stands at the call of `AddProject`, names the project, and stops the merge wherever it stands. The wiring reader does not read the wiring of that project, so a call in it whose component only that wiring would give stays unread. Example: the AppHost calls `AddProject<Projects.Payouts_Domain>("domain")`, and the folder `Payouts.Domain` lies in the library area `domain`. Structure lint names the project `Payouts.Domain`, and a call by the base `API_URL` in `PayoutsClient` is unread.

**`WithReference` gives a started project the address of another under the name of its resource.** A base whose host is that name reaches the component of the resource. Example: the AppHost calls `WithReference(api)` on `worker`, and `worker` creates its client with the base `https+http://api`. A call of `/api/payouts/42` on that client gives the need `api: GET /api/payouts/42`.

**A call whose component neither its entry nor the wiring gives is unread.** Example: the AppHost of `payouts` does not fill `BANK_URL`, so a call by the base `BankUrl` under an entry with no `component` is unread.

**A call in code that several started projects run takes the component that their wiring gives.** A project that fills no setting of the base adds nothing. Where two projects fill the base with two different components, the call is unread. Example: `api` and `worker` both run `PayoutsClient` of `Payouts.Domain`, which takes its base from `API_URL`. The AppHost fills `API_URL` only on `worker`, with the address of `api`. A call of `/api/payouts/42` in `PayoutsClient` then gives the need `api: GET /api/payouts/42`.

**The first entry that matches a call decides.** A call that no entry matches is unread, so its Check stays unnarrowed and is owed by every edit. A team does not have to type its clients. A team that wants typed clients makes them a convention with a structure rule.

**The builder names only the unread calls that an entry picks out.** It cannot tell which other calls send a request. The rules that guard a finder keep such calls out of the code, and the harness log shows a call that slipped past. Example: the entry `tests-call-api` picks out a test's call of `HttpClient.SendAsync`, and the builder cannot read its route, so it names the call as unread. A test that opens a `Socket` breaks the rule `tests-use-no-lower-level-http` instead.

**A segment with a hole keeps its fixed text when routes are matched.** A hole is a part of the path that the code fills at run time. Example: a call of `/api/payouts/export-${month}.csv` does not meet `GET /api/payouts/summary`, although a hole alone would stand for any segment.

**A need writes a hole as `{name}` where one variable fills it, and as `{}` otherwise.** The name counts for nothing when routes are matched. Example: `$"/api/payouts/{id}"` gives `api: GET /api/payouts/{id}`, and `$"/api/payouts/{payout.Id}"` gives `api: GET /api/payouts/{}`.

**The builder reads a helper whose path parameter goes straight into the call.** Example: a test of `website-e2e` has a helper `open(path)` that hands `path` to `page.goto`. The call `open("/payouts")` gives the need `website: GET /payouts`.

**A call inside a loop is unread.** Example: a test opens the page of each payout in a loop. Its Check stays unnarrowed.

### Links in planning

**A need finder narrows only while the rules that guard it hold.** A finder is the part of a structure profile that finds an offer or a need in code. A `[[need]]` entry is the need finder for calls, and its `guarded_by` is a list of rule ids. The finder narrows only while every named rule has an enforcer, so it is not `level = "review"`, is not `level = "warn"`, and passes on the current code. While one does not, every unit of the far component counts for every Check whose tests use that finder, because the unseen call may sit in a helper that many tests reach. A finder with no `guarded_by` never narrows. An offer finder needs no guard: a need whose offer it misses meets no offer, and its Check stays unnarrowed. The examples of narrowing in this document assume a guarded finder. Lint still matches the links of such a finder. Example: the finder `tests-call-api` of the payouts `api` reads the calls through `HttpClient`, and its guard forbids lower-level HTTP in tests.

```toml
[[rule]]
id = "tests-use-no-lower-level-http"
says = "A test reaches api through HttpClient."
forbidden = { fact = "low_level_http", in_roles = ["test", "apparatus"] }

[[need]]
name = "tests-call-api"
receiver = "System.Net.Http.HttpClient"
component = "api"
guarded_by = ["tests-use-no-lower-level-http"]
```

Here `low_level_http` is a declared fact, one row for each call that sends a request below `HttpClient`, such as a call on a `Socket`. `in_roles` keeps the rows of units of those roles. A test helper that opens a `Socket` breaks the rule. Until the code is fixed, every unit of `api` counts for the Checks whose tests use `tests-call-api`. A rule of the payouts `website` that only one client module calls `fetch` guards the finder of `website` in the same way.

**A finder names its guarding rules, because a stopped merge is not enough.** A stopped merge does not say which rules make a finder complete. It does not act in a worktree before the merge, or outside the managed folders. It does not remove violations that are already on the target branch. Example: an old helper on the target branch opens a `Socket`, and `tests-call-api` does not narrow until the helper is changed.

**A guarding rule passes only when it reports nothing, also outside managed folders.** Planning does not run its planted cases. Structure lint reports a rule that has none. Example: an old helper outside the managed folders opens a `Socket`, so `tests-call-api` does not narrow.

**A link through an address joins a unit that calls a route and the unit that offers it; they share no code.** For example, the page `website/app/payouts/[id]/page.tsx` calls `GET /api/payouts/{id}`, which the slice `Payouts/GetPayout` offers.

**A link through an address counts for planning and not for owned code.** Planning follows the link, so an edit of `Payouts/GetPayout.cs` owes the Checks whose browser tests open that page. Owned code does not follow the link, so the page is not a referrer of the slice, and the slice stays in the owned code of the Requirement that owns it. Owned code therefore never crosses a link.

### Landing addresses

A test that follows a link by a click reaches a page the builder cannot see from the click.

**A test's stated landing address is a need, like a page it opens.** For example, the test `payout-row-leads-to-the-payout-page` opens `/payouts`, clicks a row and waits with `WaitForURLAsync("**/payouts/42")`. The need `website: GET /payouts/42` meets the page of one payout, so an edit of that page owes the Check.

**A click whose test states no landing address adds no need.**

**A landing call is a `[[need]]` entry like any other.** The structure profile names its receiver, its methods and its verb. For example, it names Playwright's `WaitForURLAsync` and `ToHaveURLAsync`. Its component comes as for any `[[need]]` entry.

**The key `address` says in which form the call states its address.**

| `address` | What the builder reads |
| --- | --- |
| `path` | the default: a path, as in any other call |
| `glob` | the path, without a leading `**`, the query and the fragment |
| `regex` | the path, only when the pattern is a plain path. Otherwise the call is unread |

For example, `WaitForURLAsync("**/payouts/42")` with `address = "glob"` gives the need `website: GET /payouts/42`.

**A form that names only part of a path gives no need, and the call stays unread.** A guess would meet the wrong pages. Example: Cypress's `cy.url().should('include', '/payouts')`.

**The builder knows no test library by name.** It reads only what the structure profile declares.

**An assertion that takes the page's address and checks it in the test's own code is counted, not read.** Example: a test takes the address of the page as a text and asserts that it ends with `/payouts/42`. That assertion gives no need.

### Files that are not units

**One rule covers the files that are not units of a code kind.** Such a file is an input of the Checks whose suites use its area. A suite uses an area when the area builds a component that the suite starts, holds the suite, or is run by the suite's wiring. The rule of use narrows only when a graph builder computes the uses.

**A suite uses a library area when the area holds the suite, or when the suite starts a component that reaches the library.** A library area builds no component, and no wiring runs it. Example: `holidays.json` in `Payouts.Domain` is in no unit. `api` and `worker` reach `domain`, so an edit of `holidays.json` owes every Check of `api-tests` and of `worker-tests`. A suite that starts only `website` does not use `domain`, and the edit owes none of its Checks.

**A unit that no reference reaches and no suite loads owes only the floor. A file that is in no unit owes every Check of the suites that use its area.** Structure lint makes such a unit of the role operation, private or shared a finding, see Code that nothing references. A unit of a code role outside the managed folders takes the global fallback instead, and so does apparatus there that nothing reaches. The rule for a file in no unit is the global fallback, which also serves those units outside managed folders, see Code that nothing references.

Example: the text of the email that asks for an approval is in no unit. Its area builds `api`. An edit of it owes every Check of the suites that start `api`.

**A file that a suite names under `loads` is owed through `loads` and not through its area:** an edit of it owes every Check of the suites that load it and no other.

**An area that no suite uses owes every Check of its repository.** Example: an agent edits a file of an area `payouts-scripts` that no suite uses. Every Check of the repository is owed.

**A file in no area owes every Check of its repository,** as a file of an area that no suite uses does. Lint reports such a file, see Project topology. Example: an agent creates `website/services/` and runs `azimuth status` before it places the folder. Every Check of `payouts` is owed.

**Until a graph builder reports the areas that a suite's wiring runs, every suite uses an area that builds no component.** This rule leaves out a library area, whose uses follow the components that reach it. Example: an area `apphost` of `payouts` holds the AppHost and builds no component. An edit of its settings file owes every Check of `payouts`.

**The area `model`, which holds the model files, owes no Check by the code part.** Example: an edit of a claim in a `verification.md` changes the claim part of its Check and no code part.

### Files that code reads by path

Some files are read by code at run time through a path, not through a reference. For example, `api` reads the folder of export templates at every start, and the path stands only in a settings file.

**A `[[reads]]` entry of the structure profile names the files code reads by path and the unit that reads them.** It holds the pattern of the files and the unit.

```toml
[[reads]]
files = "templates/exports/**"
by = "Payouts.Api.Exports.TemplateReader"
```

**An edit to a file under the pattern counts as an edit to the unit that reads it.** Such a file is owed through its reader and not through its area. For example, an edit to an export template owes the Checks whose tests reach the template reader.

**Structure lint reports a pattern that matches no file, and a reader that is no unit.**

**The builder does not follow settings files to find such paths**, because a rule that read them would depend on one framework's configuration.

### The floor

**An edit to files a suite counts that owes no Check of that suite owes the suite's Check with the fewest tests. A suite the edit does not touch owes nothing.**

The files a suite counts are the files of the areas it uses. The files of the area `model` and the project file are not among them. The suite's floor Check is its Check with the fewest tests; between two with the same number, the one whose id sorts first. The fingerprint of the floor Check has one more part, floor: the digests of the files the suite counts that no Check of the suite has among its inputs. An edit to one of those files changes that part, so the floor Check is owed.

When a Check is added or removed, the floor part changes, so the floor Check is owed once.

**The floor part also holds the ids of the Checks of the suite, sorted.** So adding or removing a Check changes it, also when no file moves in or out of it. When another Check becomes the floor Check, the part moves to that Check, and both are owed once. Example: a new Check joins `api-tests`. The floor part of `payouts-are-listed-newest-first` changes, and that Check is owed once.

**The core counts the tests of a Check in the graph,** so the count needs no result. Example: a Check whose marker stands on a test class with three tests has three tests.

Example: an agent edits `Common/PayoutExport`, which nothing references and no suite loads. No Check of `api-tests` has it among its inputs. The floor Check of `api-tests` is `payouts-are-listed-newest-first`, which has one test. The digest of `Common/PayoutExport` sits in the floor part of that Check, so the edit makes it owed. `website-tests` starts `website` and uses a stand-in for `api`. The edit does not touch it, so it owes nothing.

### Fingerprint

A fingerprint answers one question for one Check: is everything that could change its outcome the same as when it last ran? If it is, the earlier result stands.

**A part is one kind of thing that could change the outcome.** Each part has its own digest, so when a fingerprint differs, Azimuth can say which kind of thing changed.

**A fingerprint is a hash of named parts:** claim, tests, operation, helpers, global, other, floor, environment, method.

| Part | What it holds |
| --- | --- |
| claim | the Check's claim text and its effective condition |
| tests | the Check's test files and the apparatus they reach |
| operation | the operations its tests reach |
| helpers | the shared, private and setup units its code part reaches |
| global | global code, what global code uses, and the database schema |
| other | files of no unit the Check owes, the files its suite names under `loads`, and the digest of its suite's own `[[suite]]` table in the project file |
| floor | the digests of the files the suite counts that no Check of the suite has among its inputs; only the floor Check has it |
| environment | where the run happens |
| method | how the measuring was done |

Example: an edit of the approval policy changes the helpers part of a Check of `ApprovePayout`. An edit of the slice `Payouts/ApprovePayout` changes its operation part.

**What a Check owes and its code part does not reach stands in its part other.** That covers a unit outside managed folders, a file that no graph covers, and every file that an unnarrowed Check owes. A test outside managed folders is not among them, and neither is apparatus there that a test reaches. They stand in the part tests of their Checks, as inside managed folders. A unit stands in the part of its role only when the code part reaches it. The floor part keeps its own files. Example: `Approvals/` of the payouts `api` is not managed, and a Check of `ApprovePayout` does not reach the slice `Approvals/GrantApproval`. An edit of that slice changes the other part of the Check, and not its operation part. The tests under `tests/Api.Tests` are not managed either, and an edit of `FakeBank` changes the tests part of the Checks whose tests reach it.

**The method part says how the measuring was done.** A result obtained in another way is not comparable. The part holds the provider stack with its versions, the structure profile digest and the digests of the packages used.

**The digest of each part is stored with the result.** Explaining why a Check is owed then costs one comparison.

**Without a provider the fingerprint has four parts.**

| Part | Without a provider | With providers |
| --- | --- | --- |
| Claim | the Check's claim text followed by its effective condition, normalized | the same |
| Files | one part for every file of the repository. The tree is stored as a commit's tree id plus the entries that differ from it | split into tests, operation, helpers, global, other and floor |
| Environment | one fixed value on a developer's machine. No fact is measured | the name of the reference environment |
| Method | the scheme names and the object format of the repository | plus providers, structure profile and packages |

"An input changed" names the part and, for files, the files that differ. The core rebuilds the list of the kept result from git and compares it with the current list. When the files part splits, the scheme name changes and every Check is owed once.

**The wide reading commands count the files, and `azimuth check show` names them.** In the text of `azimuth status` and `azimuth requirement show` an owed Check says how many files differ. `azimuth check show` prints the list, because it is the command that answers why a Check is in its state. The structured form keeps `files_changed` for every Check in all three, since an agent does not read it as lines.

The cost. A person who wants the names runs one more command.

Example: a change edits 33 files while the fingerprint is coarse, so all 11 Checks of the project are owed with the same 33 files. `azimuth status` prints 11 lines that end with "33 files changed". Naming the files under each Check would print 363 lines that say one thing.

**The adapter's version is recorded with each result and is not part of the fingerprint.** The core learns it only from a report, so only after a launch, and a fingerprint must be computable with nothing started. An upgrade is seen through the pin, which is a tracked file and so an input. The limit is the one below: an adapter installed outside the tree can change with no fingerprint moving, and CI restores the pinned version and runs everything. When a provider narrows the list of files, it keeps the pin an input of every Check of the suite.

**The core keeps the file that pins a suite's adapter an input of every Check of the suite.** It stands in the part other. The core knows where its own adapters are pinned: the `.config/dotnet-tools.json` nearest above the suite's folder for the xUnit adapter, the `package.json` that lists the Playwright adapter, and the project file for the adapter for `cargo test` and the command adapter, which take the CLI's pin. A suite whose adapter is pinned elsewhere names that file under `loads`. Example: an agent raises `azimuth-xunit` in the `.config/dotnet-tools.json` of `payouts`, and every Check of `api-tests` is owed.

**The digest of a suite's own `[[suite]]` table in the project file is an input of every Check of the suite.** It stands in the part other. An edit of another suite's entry, of an area or of any other key owes nothing through it. A suite whose adapter the project file pins keeps the whole project file as an input, by the rule above. Example: an agent adds `needs = ["docker"]` to the entry of `worker-tests`. Every Check of `worker-tests` is owed, and no Check of `api-tests` is owed through the project file.

**The project file is an input of a Check only through its rules: the suite's own entry, and the pin of an adapter.** It is never a file of the role other, whatever area mounts it.

The version is the one the adapter reports. The core compares it with nothing, also not with the version of the adapter's package.

One limit. On a developer's machine a tool can change with no file changing, and the fingerprint does not move. The kept pass is then stale on that machine. The guard is the same as for an ignored file: CI runs everything.

Example: the `global.json` of `payouts` pins the .NET SDK with roll forward to the latest patch. A developer installs a newer patch. No file changed, so status still says "proven on this machine", although the Checks last ran under the older SDK. The next CI job runs them under the SDK of its own image.

**Code and other input files are hashed as exact bytes, as git stores them.** An invisible difference in code can change behavior: in C# a line ending inside a multi-line string literal is part of the value. Hashing what git stores, not what the working tree shows, keeps a Windows machine and Linux CI on the same fingerprint for the same commit.

**The tree on a developer's machine is what git would commit if everything were staged now.**

| File | Input? | Hashed as |
| --- | --- | --- |
| Tracked, edited or not | yes | its content in the working tree, in the form git would store |
| New, not ignored | yes | the same |
| Deleted in the working tree | no | it is gone |
| Ignored by git | never | not hashed |

A new file changes the build before it is committed, so tracked files alone are not enough. Staged or unstaged makes no difference. After a commit of exactly that state, CI computes equal digests for the claim and the files, so a local result and a reference result describe the same content. They differ only in the environment part.

One limit. An ignored file can change a local result, and Azimuth cannot see it. The merge gate counts reference results, and CI starts from a clean checkout where ignored files do not exist.

**The digest of a file is git's own object id.** Azimuth does not hash file content with an algorithm of its own.

|  | A hash of Azimuth's own | Git's object id |
| --- | --- | --- |
| "The form git would store" | Azimuth must copy git's rules for line endings and filters | true by construction |
| A clean checkout | every file is read | git already holds the id of every file, so no file is read |
| File mode and symlinks | extra rules | already in git's tree |
| From a digest back to the content | impossible | git shows it, on any clone |
| Strength | chosen by Azimuth | that of the repository |

For an edited or a new file, git computes the id of the content in the working tree without storing it. The list of a tree holds the path, the mode and the id of each file, as git's own tree does. The object format of the repository is recorded in the method part.

The input is already defined as git's view, so a second hash of the same thing could only disagree with it. And a digest that leads back to content is useful later: anyone with a clone can look at the file a record speaks about, and the server never holds source code.

The weak point. Most repositories use SHA-1, and two crafted files with one id can be made for money. Git cannot store both in one repository, so the forged one never travels past the machine it was made on. The commit id that CI checks out has the same strength, so Azimuth cannot be more certain about content than the commit it is attached to.

Two limits. A file that git was told to assume unchanged is invisible when edited, on that machine only. The inside of a submodule is seen as one commit id.

Example: in a repository of 3,870 tracked files and 130 MB, git gives the ids of all files in 0.03 s and the changed paths in 0.08 s. A SHA-256 over every file takes 1.2 s, on every command that needs a fingerprint.

**A stored tree is a commit plus what differs from it.**

| The tree a run saw | What the store keeps |
| --- | --- |
| Exactly a commit | the id of that commit's tree |
| A commit with local edits | the id of that commit's tree, plus one entry per path that is edited, new or deleted |

Kept or owed is decided by the digest of the files part alone, and the decision never reads the list. The list only explains which files differ, and it is rebuilt from git on demand. If git no longer has that tree, the explanation shrinks: status says "files changed" and names no file. That happens after a branch is deleted and git has cleaned up, or in a shallow clone.

The cost. The explanation depends on git's housekeeping, which Azimuth does not control. No state depends on it.

Example: an agent runs `azimuth run` 40 times in one change, each time with a few edited files on top of the last commit. Each run stores one tree id and a handful of entries, well under a kilobyte. A full list for a repository of 3,870 files would be about half a megabyte each time.

Example: the test project of the payouts `api` lists no files to compile, so .NET compiles every `.cs` file in its folder. An agent creates a new test file there and runs `azimuth run` before any `git add`. The file is an input, and the results carry a digest of the files that CI reproduces after the commit. A change to the ignored `website/.env.local` moves no fingerprint.

**Model text is normalized before hashing.** The Unicode form is NFC. Every line ending becomes LF. Spaces and tabs at line ends are removed. Nothing else is folded. Re-wrapped paragraphs and Markdown styling would need a parser inside the digest, and a parser upgrade would then make every review stale. Characters that only look alike are different text.

**Every digest names the scheme that produced it.** The rules can then change without silent mismatches.

**A scheme is a named rule for computing one kind of digest.** Its name is a word and a number, and the number goes up whenever the same content could give a different digest.

| Scheme | What the rule fixes | Changing it makes |
| --- | --- | --- |
| `text-1` | how model text is normalized and hashed. The hash is SHA-256, written as lowercase hex | every claim digest different, and with a server every approval and review |
| `file-1` | the digest of one file's content, which is the object id git gives it | every file digest different |
| `parts-1` | which parts a fingerprint has, which files go into each, and how they combine | every fingerprint different |
| `parts-2` | the same for a Check that no graph builder reads, and the split of the files part for one that a builder reads | every fingerprint different |
| `record-1` | the canonical form of a record and the digest of its bytes, which names its file | every stored record unreadable |
| `view-1` | the digests of a view: of its read log, of its method and of a slot's inputs | every view and every slot stale once |
| `watch-1` | which parts a review watches, what goes into each, and how they combine | every review stale once |

A digest is written with its scheme, as in `text-1:9f3a`, and two digests of different schemes are never equal. The hash algorithm is part of the scheme and is written nowhere else, with one exception: `file-1` uses the algorithm of the repository. One CLI version computes exactly one number of each scheme and never an older one. A result under another number is not comparable, so its Check is owed. The scheme is not a setting: it comes with the CLI version, which the project file pins, so every machine of a project uses the same numbers. The owed reason names the scheme that changed, for example "method changed: `parts-1` became `parts-2`".

**The layout of `parts-1` is fixed, byte for byte.** Another tool must be able to compute the same fingerprint from the same tree. Every digest of the scheme is SHA-256 over these bytes:

| Digest | The bytes |
| --- | --- |
| The files part | the line `files`, then one entry for every file, sorted by path: the mode, the object id and the path, separated by one space and ended by a zero byte |
| The environment part | the line `environment`, then the name of the environment. On a developer's machine the name is `this machine` |
| The method part | the line `method`, then `schemes` with the scheme names sorted and separated by one space, then `object_format` with the format of the repository |
| The fingerprint | four lines in the order `claim`, `files`, `environment`, `method`. Each holds the name, one space and the digest of that part |

**The layout of `parts-2` is fixed, byte for byte, in the same way.** A Check that no graph builder reads keeps the four parts, laid out as in `parts-1`. Its files part then ends with the line of its suite's own entry, as the part other does, so an edit of that entry owes the Check also where the project file lies in another repository. For a Check that a graph builder reads, every digest of the scheme is SHA-256 over these bytes:

| Digest | The bytes |
| --- | --- |
| The parts tests, operation, helpers, global, other and floor | the line with the name of the part, then one entry for every file of the part, as in the files part. A part with no file holds only its name line. After its files, the part other holds one line: `suite`, the suite's name and the SHA-256 of the suite's `[[suite]]` table in the canonical JSON of RFC 8785, separated by one space. After its files, the part floor holds one line for each Check of the suite, sorted by id: `check`, one space and the Check's id |
| The environment part | as in `parts-1` |
| The method part | the bytes of the method part of `parts-1`, then one line for each graph builder of the repository, sorted: `provider`, its name and its version, and the version of rust-analyzer where its graph names one. Then one line for each area with a structure profile, sorted by area: `profile`, the area, and the object ids of the structure profile and of its concern files in the order of `include` |
| The fingerprint | one line for each part, in the order `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `floor`, `environment`, `method`. Each holds the name, one space and the digest of that part. Only the floor Check has the line `floor` |

A file stands in the part of each unit that holds it. Example: `Payouts/ApprovePayout.cs` holds one unit of the role operation, so it stands in the operation part of a Check that reaches the slice.

**The claim part is the `text-1` digest of the claim text followed by its effective condition.** Normalize the claim text as model text. When the condition is nonempty, append LF and then one line `Context: <key>=<normalized value>` per key, sorted by key, with no last LF. One-of values use the JSON string spelling of RFC 8785. Inherited and repeated lines contribute each key once. A Check with no condition keeps the digest of its claim text alone. Lines are separated by LF, and only the four lines of the fingerprint each end with one.

A changed condition makes the Check owed with "claim changed", also when a provider has removed the intent file from its files. The approval of the claim becomes stale too. No extra fingerprint part holds context; reported values of unstated keys are not fingerprint inputs of their own.

The cost. The reason says "claim changed" and does not name the changed condition line.

Example: changing `Context: payouts.region="no"` to `Context: payouts.region="se"` makes the Checks of `payout-is-sent-at-once` owed even when no code changed.

The adapter's name and version are written in the record and are not in the method part. The file that pins the adapter is a file of the tree, so raising the pin moves the files part.

There are separate schemes and not one, because a change in how files are grouped must not change a digest of model text. With a server, that would make every approval of a person stale for a reason that has nothing to do with what was approved.

The cost. A change of `text` after approvals exist is expensive. That is the reason to keep its rule small.

Open: how approvals survive a new `text` scheme.

Example: the fifth increment of the core splits the files part, so the CLI moves from `parts-1` to `parts-2`. Every Check is owed once, with the method as the reason. The claim digests stay under `text-1` and the file digests under `file-1`, so the stored lists of files stay valid and one `azimuth run` settles it.

Example: the `payouts` repository has no `.gitattributes`, and, for example, 500 tracked text files contain Windows line endings. A cleanup commit changes their bytes without changing a visible character. For code, making Checks owed once is correct. For model files, normalization keeps every review and approval current.

```
$ azimuth check show payouts-are-listed-newest-first
Owed: inputs changed since the kept result (CI, commit 8c9d02d, 2 days ago)
  helpers   Common/Paging.cs   changed
  claim, tests, operation, global, other, environment, method: unchanged
```

The Check id in this example is invented.

### Why a Check is owed

**There is no `azimuth plan` command.** `azimuth check show <id>` prints why a Check is owed, beside the changed part and files. `azimuth status --json` carries the same for every owed Check.

| Reason | What it means |
| --- | --- |
| global | an edit of global code or of what it uses |
| reached | an edit of code that the Check's tests reach by a need or a reference |
| test | an edit of the Check's test or of apparatus that the test reaches |
| schema | an edit of the database schema |
| setup | an edit of code that joins through a setup, because the code part holds a unit that the setup or its start tasks use directly |
| fallback | an edit of a file in no unit, or of a unit outside managed folders, which takes the global fallback: it owes every Check of the suites that use its area. A test never takes it, and apparatus takes it only outside managed folders when nothing reaches it and no suite loads it, see Managed folders |
| floor | the edit owes no other Check of the suite, and this Check has the fewest tests |
| loaded | an edit of a file that the suite names under `loads` |
| read by | an edit of a file that a unit reads, as a `[[reads]]` entry of the structure profile says, where the Check reaches that unit |
| unnarrowed, unread route | a test has a route that the builder could not read |
| unnarrowed, no offer | a test needs a route that no unit offers |
| unnarrowed, unseen call | the harness log holds a link that no need finder read from a test of the Check or from what it reaches |
| unnarrowed, builder failed | the builder failed |
| unnarrowed, unread test | a marker of the Check enrolls no test that the graph holds |
| no builder reads this suite | no graph builder reads the suite, and the edit is inside its build closure, or anywhere in its repository where it has no build closure |
| would owe if managed | what planning would owe if the units outside managed folders were in managed folders, see Layers |

Example: `azimuth check show` for a Check of `ApprovePayout` says "schema" and names the new migration.

**"Would owe if managed" is no entry of `owed_by` of its own.** It stands as `would_owe_if_managed` on the entry whose reason is `fallback`. Example: an edit of a slice in `Approvals/` gives a Check of `ApprovePayout` one entry, `fallback`, with `would_owe_if_managed` `false`.

**A deleted file owes the Checks whose last result held it among their inputs. Their entry takes the global fallback and holds `would_owe_if_managed` `true`.** A fingerprint holds only the files of the current tree, so a deletion changes only the parts that held the file. Example: `ApprovePayout` is the only unit that references `Payouts/ApprovalLimits.cs`. An agent moves its code into `ApprovePayout` and deletes the file. A Check of `ApprovePayout` is owed, because its tests reached the file. A Check of `RefundPayout` stays kept, because its tests never reached it. The core finds the reason from the units of the current tree, and a deleted file stands in none of them. Example: the entry of `Payouts/ApprovalLimits.cs` in the Check of `ApprovePayout` says `fallback`, and not `reached`. With every folder managed the file would still stand in no unit, so the entry holds `true`. Example: an agent deletes the slice `Approvals/GrantApproval.cs`, outside the managed folders, which no test of `ApprovePayout` reaches. The slice took the global fallback, so a Check of `ApprovePayout` held it and is owed. Its entry holds `true`, where an edit of the same file gives `false`. A deleted unit that only the floor held owes only the floor Check, also with `fallback`. Example: an agent deletes a shared unit that nothing references, and only the floor Check of `api-tests` is owed. A deleted migration takes the fallback too, and not the reason schema. The store keeps the tree of the last result and not its graph, so the core cannot tell that the file was a migration. Example: an agent deletes `Migrations/20261101_AddPayoutCurrency.cs`. Every Check that starts `api` held the schema, so each is owed, and `azimuth check show` for a Check of `ApprovePayout` says "fallback" and not "schema". A deleted file that the suite names under `loads`, or that a `[[reads]]` entry matches, keeps that reason, because those rules match the path and not a unit.

The cost. The entry of a deleted migration does not say schema, and "would owe if managed" shows no smaller set for a deleted file.

### Two roles for methods

| Role | Decides | Examples |
| --- | --- | --- |
| Input provider | Which results are kept | Build closure, reference graph with a structure profile, coverage |
| Ranker | Only the order of owed Checks | The default order below. A model or an agent, later |

**Only an input provider can make a result kept.**

**"Input provider" is the general term:** a build closure, a reference graph with a structure profile, and coverage are input providers. "Graph builder" names only the provider of the reference graph. A graph builder reads a structure profile and reports facts. Example: a graph builder reports that `ApprovePayout` references the approval policy. The build closure is an input provider and not a graph builder.

**Default ranking.**

1. Checks that failed last time.
2. Checks whose own operation or test changed.
3. Checks whose referenced helper changed.
4. Checks touched only through global or shared units.

Inside a group, Checks that never ran come first, then the cheapest.

**A Check takes the first group that fits the parts that changed.** The parts claim, tests and operation are its own operation or test, and a Check with no result counts there too. The part helpers is a referenced helper. Any other part puts the Check in the last group. The cheapest Check is the one whose tests took the least time in its latest result, and between two equal ones the id that sorts first comes first. Example: an edit of the approval policy and of the global middleware puts a Check of `ApprovePayout` in the third group.

### Layers

Providers combine as layers in a stack. Each layer narrows inside what the previous one left.

| Layer | What it does |
| --- | --- |
| Build closure | Sets the boundary and supplies everything that is not code |
| Reference graph with the structure profile | The graph builder reports facts, and the core computes the code part from them, see The code part |
| Coverage. Later | Keeps only the code that ran in this Check's tests |

**A layer that reports a list of files removes only what it understands.** Its provider declares which roles it may narrow. If its list drops a file of another role, that is a finding and the file is added back.

**A disagreement is a finding.** If coverage shows code that ran and the graph did not reference, the graph has a hole. The code is added and reported.

**Coverage must not drop constants, attributes or declarations.** The graph's entries for them stay.

**Planning follows the managed folders.** A unit of a code role outside them takes the global fallback, see Managed folders. So does apparatus outside them that nothing reaches. Planning also says what it would owe if those units were in managed folders, as "would owe if managed". `azimuth check show <id>` and `azimuth status --json` print it beside the other reasons. Example: `Approvals/` of the payouts `api` is not managed. An edit of a slice there owes every Check of the suites that use the area `api`, and "would owe if managed" shows the smaller set.

**The stack and its versions are part of the fingerprint.** Machines may use different stacks. A developer computes closure and graph. CI adds coverage and stores the lists.

**A new method runs in a trial mode first.** Its lists and rankings are stored in the commit record and decide nothing. The server scores them from the project's own history. The trial mode of a provider gets its name at the server rung. The candidate is "shadow".

### What a provider gives the core

**An input provider other than a graph builder speaks to the core in files, or in named parts of a file.** The core never learns why a file is on a list. A graph builder gives the core facts, see What a graph builder gives the core. The rules of a report below are for a provider that reports a list of files, such as the build closure.

**A provider's report holds rules that the core applies alone.** A fingerprint must be computable with nothing started, and a build closure can only come from the build tool. So the tool is asked rarely, and its report is kept.

| Part | Rule |
| --- | --- |
| The inputs | folders and single files, never a list of every file. The core expands a folder on the tree itself, so a new file in it is an input at once |
| The sources | the files the report was computed from. For .NET these are the project files, the lock files and `global.json` |
| Storage | the core stores the report in the local store under the digest of its sources. While they are unchanged, any command computes the fingerprint from the stored report |
| Reading commands | they never run a provider. A changed source or no stored report means the list is unknown, and every Check of the suite is owed |
| `azimuth run` | runs the provider and stores the new report |

**Inputs and sources answer different questions.**

| | Input | Source |
| --- | --- | --- |
| The question | can this file change the outcome of a Check? | can this file change which files are on the list? |
| How many | many | a handful of build files |
| When it changes | the Checks are owed. The list stays valid, and nothing is started | the list is out of date, and the provider is asked again |

There are two lists and not one, because otherwise every edit of a code file would mean asking the build tool again, and a reading command could not answer.

**The core adds every source that exists to the inputs itself.** A file that decides how the build is put together is a file the outcome depends on, and a provider must not be able to forget it. Without the rule a change of a source would make the Checks owed, the next run would get the same list, the fingerprint would equal the old one, and the old pass would stand although nothing ran. A source that does not exist is the only source that is not an input.

**A source may be a path that does not exist.** A build can change with no existing file changing, because a build tool looks for files by name in the folders above a project. The provider names the places where its tool would look. A file that appears at such a path is a change of a source, the same as an edit.

**A glob in a build file becomes its base folder in the report.** A new file there is then an input with nothing started.

For .NET the absent sources are `Directory.Build.props`, `Directory.Build.targets`, `Directory.Packages.props` and `nuget.config` in each folder from the project up to the root of the repository, and `global.json` where it is missing.

**The file that pins a provider is always a source of its reports, and a stored report records the provider's name and version.** A newer provider may give a different report, so results kept under the old one must not stand. Raising the pin makes every stored report of that provider invalid, the lists are unknown, and the Checks are owed. The method part of a fingerprint takes the provider's name and version from the stored report, so nothing is started to compute it.

The cost. Folder grain is coarser than the real build: an edit to a README inside a project folder makes that suite's Checks owed. After a change to a source, status says owed and cannot name the files until the next run. Sources are inputs of every Check of the suite, so raising any tool in the pin file makes the whole suite owed, also a tool that has nothing to do with the build, because the core does not read inside that file.

Two holes stay. A provider may miss a file that the build takes from outside its folders, and isolation in CI is the guard, because the suite is built there in a folder that holds only the listed files. And a provider may forget a place where its build tool looks. Isolation does not catch that one, because a file that changes compiler options breaks no build when it is missing. The referee is the only guard there: it runs kept Checks again and reports a contradiction, at most one referee period later. A provider installed outside the tree can also change with no file changing, which is the limit already stated for an adapter, with the same guard: CI restores the pinned version and computes everything itself.

Open until the list of increment 5: the request and the report of a provider as formats, the name of a stored report's file, the reason shown for an unknown list, and the way a suite with no structure profile lists files that its tests read at run time.

**The reading commands and lint run the graph builder, starting from its cache.** `azimuth status`, the other reading commands, `azimuth lint` and `azimuth structure lint` run it, because the code part and the lines held against the graph need it. The builder reads code and starts no test. While it runs, a command prints one line on standard error, such as "reading the code of area api", and its document on standard output stays the same. When the builder fails, every file of its area takes the global fallback, and the command names the fault. Example: an agent runs `azimuth status` in a new worktree of `payouts`; the builder makes a cold pass, and status prints one line about it before the list.

**A reading command and `azimuth lint` answer when a graph builder fails, and a `structure` command stops.** A builder fails when it is missing, ends with a failure or prints no document. `azimuth status`, the other reading commands and `azimuth lint` then give every file of its area the global fallback, name the fault on standard error, and end as they would without the fault. A `structure` command ends with status 2, because it has no facts to show or judge. A document of another format, and a key that the builder refuses, stop every command with status 2. Example: the builder of `api` crashes during `azimuth status`. Status names the fault, shows the Checks of `api-tests` owed with the reason `unnarrowed, builder failed`, and ends with 0. `azimuth structure lint` in the same tree ends with 2.

Example: four files of `payouts` show the cases. `src/Payouts/ApprovePayout.cs` is an input and no source: editing it can break a test and cannot change what the build includes. `Api.csproj` is both, because a new project reference there puts a whole folder on the list. `global.json` is both, because it chooses the SDK. `Directory.Build.props` does not exist in `payouts`, so it is a source and no input. If an agent creates it at the root and sets one compiler option, the stored reports are no longer valid, and every Check of the .NET suites is owed.

Example: the test project of the payouts `api` lists no `.cs` files, takes `Bank/*.json` by a glob, and references the API project. An agent adds a slice file in the API folder: no source changed, the folder rule covers the file, and status shows the Checks owed with nothing started. An agent adds a project reference: a source changed, so the list is unknown and the Checks are owed until the next run.

Example: the .NET closure provider is a local dotnet tool, pinned in the `.config/dotnet-tools.json` of `payouts` beside the adapter. An agent raises its version there. Status shows every Check of the .NET suites as owed, with nothing started. The next `azimuth run` asks the new provider and stores its report with the new version.

**Named parts.** A package supplies a splitter that returns named byte ranges of a file. The core hashes the ranges itself. Every byte outside a named range belongs to a part called rest, and every user of the file depends on rest.

**The first version ships file grain only.** Big shared files are handled by a structure rule: one type per file.

Example: `Common/Errors.cs` holds, for example, 9 exception classes, and 200 of 300 slice files reference at least one. At file grain an edit to `InsufficientFundsException` makes the Checks of 200 files owed. At class grain, or after splitting the file, it is 2.

### What a graph builder gives the core

**A graph builder reports facts, and the core decides.**

| The graph builder reports | The core computes |
| --- | --- |
| units | the code part of each Check |
| references between units, with the member used, and which of them register an offer | the owed Checks |
| the needs and offers of units, each with its link `kind` | finding unreached code |
| what each test calls | the findings of lint |
| the implementations of interfaces, with their members | |
| the start roots, where start-up begins | |
| the calls it could not read, with the reason | |

Example: the builder reports that a test of `ApprovePayout` needs a route, that the slice `Payouts/ApprovePayout` offers it, and that the slice references the approval policy. The core puts the slice and the policy into the code part of that Check.

**The builder returns facts of exactly the files as they are now.** Where it could not read some files, it returns those facts plus the files it could not read, with the reason. It never returns facts of an older tree. The core gives an unreadable file the global fallback.

Example: `Payouts/ApprovePayout.cs` is saved half written, and the builder cannot read it. The builder returns the facts of the files as they are and names this file with the reason. An edit of it owes every Check of the suites that use its area.

**The core starts a graph builder as a command and reads one document from its output.** It passes the root of the repository with `--root`, the profile with `--profile`, the project file with `--project-file` and the cache folder with `--cache`. Each concern file of the profile gets its own `--profile` after it, in the order of `include`, and the builder reads them as one profile. The document names its format, `graph-1`. A document of another format stops the command with exit status 2. The paths of `--profile`, `--project-file` and `--cache` are absolute, because the builder starts in the folder of its area. Example: in a worktree at `/work/payouts`, the core passes `--profile /work/payouts/azimuth/structure/api.toml` and `--cache /work/payouts/.azimuth/graph/api/` to the builder of the area `api`.

**The core also passes the name of the area with `--area`.** The graph builder reads the mounts of the areas from `azimuth/repository.toml` at the root. It may compile code of other areas and take wiring from it, and it reports nothing of that code. A reference into any other file of the repository names that file with `to_file` and `to_line`. `to_line` is the line of the name in the declaration that the reference names. The reference keeps its `member` and `registers` as any reference does. Example: the core passes `--area worker` to the builder of `worker`. A call of `PayoutSchedule.Next` in `worker` gives `to_file` `Payouts.Domain/PayoutSchedule.cs` and the line that declares `Next`, because that file lies under a mount of the library area `domain`.

**A reference into code of the repository whose place the builder cannot find makes its file unreadable.** Such code could lie in any unit. Example: the crate of the area `cli` depends by path on the crate in `tools/`, and rust-analyzer gives no place for an item of that crate. The builder names the file of `cli` that calls the item as unreadable.

**The core starts a graph builder in the folder of its area, with no shell.** It splits the command line on spaces, as it does for an adapter. The folder is the first mount of the area, in the order of `mounts` in `repository.toml`. For a mount that is a single file, the folder is the one that holds the file. A builder starts there for the reason that an adapter starts in its suite's folder: each stack finds its own pin. Example: the area `website` mounts `["website"]`, so `npx --no @azimuth-sh/graph-typescript` starts in `website/` and runs the version that `website/package.json` pins.

A `structure` command ends with status 2 when a builder is missing, ends with a failure or prints no document. It names the structure profile and the fault. The CLI knows the install lines of its own builders, and for any other command it names only the missing program. Example: `dotnet azimuth-graph-dotnet` ends with a failure, and `azimuth structure units` names `azimuth/structure/api.toml` with the message of dotnet and ends with 2.

**The cache of a graph builder lives in the worktree, in `.azimuth/graph/<area>/`.** A builder rewrites its cache files whole, so two worktrees writing one cache at once would spoil it. Example: two worktrees of `payouts` each keep their own `.azimuth/graph/api/`, and the first pass in a new worktree is a cold pass.

**The Rust graph builder keeps the document of its last pass on disk**, under the digests of the files it read, the `Cargo.toml` and `Cargo.lock` files and `rust-toolchain.toml`. While none changed, it returns that document. Any change takes a full pass, because rust-analyzer keeps nothing between runs. Example: an agent runs `azimuth status` twice with no edit, and the second run starts no rust-analyzer.

**The structure profile and the builder's version count as inputs of that document too.** So do the files of other areas that the workspace builds, because the lines that references name move with them. A stored document that the builder cannot read takes a full pass. Example: an edit of a `[[fact]]` entry in the profile of `payouts-cli` takes a full pass. So does an edit of `tools/src/lib.rs`, which lies in the area `tools`.

**The Rust graph builder adds a file that `include_str!`, `include_bytes!` or `include!` names to the files of the unit where the macro stands.** Example: the slice that renders the approval email reads its template with `include_str!`, so an edit of the template is an edit of that slice.

**The Rust graph builder reports a file as unreadable where a macro in it was not expanded.** References inside such a macro are unknown. Example: a file of a Rust service calls a function-like macro whose arguments name items of the crate, and rust-analyzer resolved none of them. An edit of the file owes every Check of the suites that use its area.

**The Rust graph builder reads the code as the adapter for `cargo test` builds it on the machine:** with the default features, for the machine's target and with `cfg(test)`. Code that a `cfg` switches off is not read, because no test of that build runs it. Example: `payouts-cli` holds a function under `#[cfg(feature = "s3")]`, which is not a default feature, so its references are not reported.

**The .NET graph builder reports a file as unreadable where the compiler reports an error in it.** The reason is the first error, with its line. Example: `Payouts/ApprovePayout.cs` is saved with a missing brace, and the builder names it with that error and its line.

**In a library area the .NET graph builder reads the files of a global kind as global units, and never as start-up code.** Start-up exists only in an area of a component, because only a component starts. So the builder of a library area reports no start roots, and `run_by_start_up` matches nothing there. Example: the kind `clock` of `domain` has the role global and matches `Payouts.Domain/PayoutClock.cs`. The builder of `domain` reports `PayoutClock` as a global unit and reads no start-up from it.

**The .NET graph builder ends with a failure when a project that it compiles is not restored.** Every file of such a project would lose its references to packages. The projects that it compiles are those that hold a file of its area, and the projects that they reference. Its message names the project and `dotnet restore`. Example: on a fresh clone of `payouts`, `azimuth structure units` names `Payouts.Api` and `dotnet restore`, and ends with status 2.

**The .NET graph builder keeps a cache on disk.** It holds the facts of each file under the digest of the file, an index of names, and the compile inputs from MSBuild. A pass that reads the whole project without the cache is a cold pass. A pass that starts from the cache is a warm pass. To bind a file is to work out what each name in it refers to.

| Change | What a warm pass binds again |
| --- | --- |
| an edit inside a body | the edited file |
| an edit of a declaration | the edited file, and the files that mention a changed name. A change of a base type adds the member names of both base types |
| an added file | the new file, and the files that mention its names. Only the project evaluation runs again, for the list of files |
| a deleted file | the files that mention its names. MSBuild does not run |
| an edit of a file of another area | the files of its area that reference code in that file, or that mention a name that changed in it |

**Some changes take a full pass:** a change of the project setup, of an implicit conversion, of an operator or of a global using. A builder with no cache also takes a full pass. Kinds are matched again on every pass.

**The project setup is what MSBuild reads to evaluate the projects:** the solution file, the project files, the `Directory.Build.props` and `Directory.Build.targets` files, `global.json`, `nuget.config` and the restored `obj/project.assets.json` of each project. A change of the .NET SDK, of the builder's version, or of a `[[fact]]`, `[[need]]` or `[[resource]]` entry also takes a full pass. So does a cache that the builder cannot read. Example: `dotnet restore` after a package upgrade changes `obj/project.assets.json` of `Payouts.Api`, and the next pass is a full pass.

**A warm pass is checked against a cold pass.** Both must give the same facts. Example: an edit inside the handler of `ApprovePayout` binds `ApprovePayout.cs` again and takes every other file from the cache.

### Coverage

Later. These rules are agreed for when it is built.

- **The list comes from the result's own run.**
- **Lookup hashes the stored list again on the current tree.**
- **Several results are kept per Check.**
- **CI records the lists.** Developers reuse them through the lookup. Static lists are always computed locally.

**Recording at the grain of a structure kind.** A structure profile package may record which endpoints served a test and translate them to files. This needs no instrumentation and works across processes.

Unmeasured: attributing coverage to single tests in component tests may need serial runs.

### End-to-end tests

**The default input of an end-to-end Check is the build closure of the whole stack.** It is owed after almost any code change. That is correct and needs nothing new.

**Narrowing is possible later** through the endpoint recording above. The frontend stays whole until it has a structure profile of its own.

## Running

A result counts only if the core produced it in one launch, from start to end.

### Suite, launch, adapter

| Word | Meaning |
| --- | --- |
| Suite | Declared. One test project by default |
| Launch | Computed. One start of a suite's runner for any subset of its tests. The adapter for `cargo test` starts one process per test inside one launch |
| Adapter | The link to one test runner |

**The adapter builds the suite, lists its tests, starts the runner and collects the reports of its components.** It reports what happened and judges neither a Check nor a condition.

**The core owns everything else.** It starts the adapter, applies the Check rule and writes results.

**The core groups the requested Checks of a suite by their effective condition and makes one launch per group.** Only the stated keys count. Launches of one suite run one after another, each with its own facility proof and time limit. A test marked for Checks in different groups runs in each group's launch. Its outcome counts only for the Check ids requested in that launch.

**Each launch gets `AZIMUTH_CONTEXT` as one JSON object of product keys to normalized text values.** A launch with no condition gets `{}`, replacing any inherited variable, and expects no component report. The adapter passes the variable to the runner, and the runner's setup passes it to the components it starts. The request carries the same condition. Azimuth sets no unstated key.

The cost. Several conditions start the same stack several times. An unstated key can differ between two machines without changing a fingerprint; the reports keep its value and source visible after the run.

Example: `website-tests` requests `payout-is-sent-at-once` with `payouts.instant=true` and `payout-waits-for-review` with `payouts.instant=false`. It gets two launches. The first receives `AZIMUTH_CONTEXT={"payouts.instant":"true"}`. A journey marked for both Checks runs twice and counts for one Check each time.

### A launch from start to end

1. The core computes each Check's input list and fingerprint from the tree.
2. It proves the suite's facilities.
3. It starts the build and the test process through the adapter.
4. It reads the report and verifies that the tests run equal the tests listed.
5. It hashes the inputs again.
6. It applies the Check rule and writes each result with its fingerprint and part digests.

**Before applying the Check rule, the core compares the component reports with the launch's condition.** For each stated key it expects every component that is both in `starts` and listed for that key. A component with no `report` is never expected, because it gives no reads. Example: `bank.sandbox` is listed for `api` and `bank`, and the suite starts both. The launch expects the value only in the report of `api`. Each expected report must give the stated typed value, applied by Azimuth. This must hold in both reads, for a separate process or a host inside the test process. A difference in an unstated key or in a read's time changes nothing. A condition that no started component can apply gives "context not applied" in both `azimuth run` and `azimuth check run`, also in a suite with Checks that have no condition.

**A launch owns the processes it reads.** A stack started outside the launch cannot serve Checks with a condition.

**The adapter reads a separate process's report right after it is up and again just before it stops.** Playwright's adapter wraps the runner's global setup and teardown: it reads after the servers start and before the tests, and after the tests before the servers stop, while preserving the suite's own setup and teardown. The adapter wraps a config that the runner loads as CommonJS, which includes a TypeScript config that the runner compiles to CommonJS. When the request lists a component, a config that the runner loads as an ES module ends the launch with a failure that says so, and the Checks get no result. The adapter's reads are the outermost: the start read comes before the suite's own global setup, and the stop read after its own global teardown. A failing global setup of the suite still gets the stop read. It gets component addresses from the runner configuration and names and report paths from the request. A read is one HTTP GET of the component's `report` path at its address, and the body of a 200 response is the document as read. Any other status, a failed connection, a body that is not JSON or no response within 10 seconds is a failed read, and its `error` says which. The adapter reads every component that the request lists, in every launch, also one with no condition. A missing address, failed read or missing second read is carried as a cause, not left out. A component with no address has `error: "no address in the runner configuration"` and no reads. A stop read that was never made, because the runner ended before its teardown, is a read with phase `stop` and `error: "the stop read was not made"`. A start read that was never made, because the runner ended before its global setup, is a read with phase `start` and `error: "the start read was not made"`.

**For a host inside the test process, the code that builds it calls the report callback right after building it and right before it is disposed.** It gives both reports to the adapter with the results. A separate process that the code of the tests starts, such as a website served for a browser fixture, is read by that code in the same way: right after it is up and right before it stops, at its report path, with the phases `start` and `stop`, and both reads go to the adapter with the results. No adapter looks at its address before the start, because no runner configuration names it; a port already taken fails that code's own start. The xUnit adapter gives the code of the tests a folder for reads. For each launch it creates an empty folder, names it in `AZIMUTH_READS`, and writes there a file `components.json` that lists the request's components with their names and report paths. The code writes each read as its own JSON file in that folder, with `name`, `phase` and either `report` or `error`. After the runner ends, the adapter puts every read it finds into the report's `components`. A file in the folder that is not a read, because it is not JSON or has no `name` or `phase`, makes the launch `crashed`, and the adapter names the file. The subfolder `links/` holds the records of the harness log, and the adapter does not read it for reads. Without `AZIMUTH_READS` the code reads nothing. Every host built under an expected component contributes two reads, including several hosts in one suite. Every such report must meet the stated condition. One wrong report leaves every Check of that launch owed, as for a separate process. Ownership of these hosts belongs to the code that builds them; the library knows nothing about collecting reports for tests.

**The adapter for `cargo test` builds once and runs each marked test as its own process.** It builds with `cargo test --no-run --message-format=json`, whose messages name each test binary and its target, and lists each binary with `--list --format terse`. A marker whose path no binary lists enrolls no test. It runs each marked test as `<binary> --exact <path>`. It runs several of these processes at once, at most as many as `RUST_TEST_THREADS` names, or else as many as the machine has CPUs, as `cargo test` decides its threads. The test passed when the process exits 0 and its summary says that exactly one test passed. Anything else is a failure. The test's own output goes to standard error, as the runner's output does for every adapter. Every process gets the launch's `AZIMUTH_CONTEXT` and `AZIMUTH_READS`. The adapter creates the folder and `components.json` as the xUnit adapter does, and collects the reads after the last process ends. A component need not run for long, but it gives its report through the context library of its stack. A variable that a test sets for its own plumbing, such as the address of a stand-in, is no key of the product.

The cost. A setup that the tests of one binary share inside the process is repeated for every marked test. The listing depends on the text form of `--list`, which Rust does not promise. The other candidates were `cargo-nextest`, a second tool for every team to install and pin, and the JSON output of the test runner, which needs an unstable flag of the compiler.

**A suite of the adapter for `cargo test` is one package.** It covers the package's library, binary and `tests/` targets, and not its doc tests, because a marker on a doc test cannot be placed. In a workspace each member package with tests is a suite of its own, which the adapter builds with `-p <package>`, and `discover` lists those packages. Each test process runs from its package's folder, as `cargo test` runs it. A marked test with `#[ignore]` is not run and is reported as `skipped`, the runner's own verdict, so its Check stays owed. The adapter has no refusal of its own: a build that fails is a report with the build's error.

Open: one process per binary as an option of a suite; a context library for Rust.

**A context that was not applied gives no result for any Check of that launch.** This comes before a failed test in the Check rule. The state is `owed`, the reason is `context not applied`, and the detail names the component, key, stated and reported values, and cause. Causes include applying being off, the context never reaching the component, an override by a named source, a reported value that differs from the stated value, a missing key or value, a value that cannot be read by its type, a wrong component name, an address already answering, a report missing or unreadable, and no started component reading a stated key. A wrong name names both the expected and reported component. Missing reports name their declared place. The local lane ends with status 1, as for a crash.

The cost. One component's wrong report loses every result of its launch, even a Check that states no key of that component. A process restarted inside the same container can escape notice between the reads.

Example: `api` reports `payouts.instant=true` from configuration, although the launch states `false`. Applying is possible, and configuration would lose to Azimuth. The Checks are owed with "context not applied: api, the context never reached the component; payouts.instant stated false, reported true". A later launch of the same suite still runs.

**A result produced this way is called verified.** Nothing written by hand or imported from a test report counts.

**If any input changed while the launch ran, the launch gives no results.** Nobody knows which content was compiled.

**A launch that crashes gives no results.**

**One limit.** The local cache is plain files, so a fake pass can be written there. It can fool only that machine. Reference results come only from CI with CI's credential. The local cache is not signed.

### Facilities and places

**A suite declares the facilities it needs,** for example Docker or `python3`. Each is proven before the launch.

**A missing facility is never a fail.** The Check is owed with the reason "cannot run here". An agent cannot declare a facility present.

**A facility is a name and a proof command, defined once in the project file.**

| Part | Where | Example |
| --- | --- | --- |
| The definition | the project file | `docker`, proven by `docker info` |
| The need | the suite's declaration | the suite of the API tests needs `docker` |
| The proof | run by the core before each launch | the command ends with success within a time limit |

A proof is a command, and never a setting. Nothing in the tree and nothing on the command line can say "present". A proof that fails, hangs or is missing means "cannot run here". The core ships no facility, because it knows no tools. `azimuth init` writes none, and a person adds a facility when a suite needs one. Until then the first run on a machine without the facility starts the suite, the launch crashes, and the Checks are owed with the crash as the reason. A change to a definition is class D, because it sits in the project file.

**The core starts a proof or an adapter directly, with no shell.** The command line from the project file is split on spaces. An adapter starts in its suite's folder, and a proof starts at the root of the repository. A proof gets the environment unchanged; an adapter gets it with `AZIMUTH_CONTEXT` replaced by its launch's condition. A proof that runs longer than 10 seconds counts as hung, and the number is fixed in the first increment.

An adapter starts in its suite's folder so that each stack finds its own pin. A dotnet tool is found by walking up to the tool manifest, and an npm package by walking up to the nearest `package.json`. From the root of the repository an npm adapter installed in an application's folder is not found, and plain `npx` would then turn to the registry for that name. A proof belongs to no suite, so the root is right for it.

Example: `payouts` holds two web applications with their own `package.json`, in `website/` and in `prototypes/website/`. Two suites name the same command line, and each starts the adapter that its own application pins.

**For `discover` the adapter starts at the root of the repository.** That verb has no suite, because `azimuth init` uses it before any suite exists. An adapter that is installed only inside an application's folder is not found from there.

**Init also asks an adapter in each folder whose package manifest lists it.** For npm that is a `package.json` with the adapter's package among its dependencies. Init starts the adapter in that folder and names that folder in the request, and the adapter reports the test projects under it. For Playwright a test project is a folder that holds a Playwright config. Init reads only manifests that git does not ignore, so `node_modules` stays out. This is no guess from the names of files: init reads one known package name in one known kind of file, and the adapter says where its tests are.

A manifest that lists the adapter while the adapter cannot be started is a stack whose adapter is not installed. Init prints the install line, and a person writes those suites into the project file. A Playwright stack is recognized by a `package.json` that lists `@playwright/test`.

**Every path in a discovery is relative to the root of the repository.** That holds for the folder in the request and for each path in the report, and `.` is the root. Init writes only the reported folders that lie under the folder it asked about, each once, and none that git ignores.

The cost. Init reads every package manifest of the repository, which is one small read each. And an application whose packages are not installed yet shows as a stack without its adapter, although its manifest names it.

**A suite's folder holds its tests and the runner's own configuration.** A .NET test project already has its project file in the folder. A Playwright config goes into the folder of its tests. The adapter starts there, and the runner finds its configuration by itself. A change to that configuration is then a change inside the suite's folder, so it is at least class C. The contract of an adapter needs nothing new for a package that holds two suites.

The command line of an adapter in the project file may carry arguments of its own, for a project that cannot move its configuration. The core adds none and passes the line on as written. The cost: a configuration outside the suite's folder is outside the judge, and nothing reports that.

Example: the payouts `website` gets two suites. `website/e2e` holds the journeys with a config that starts the whole stack. `website/tests` holds the page tests with a config that starts `website` and a stand-in for `api`. Both name the command line `npx --no @azimuth-sh/playwright`, and both find the adapter in `website/node_modules`.

The cost. An argument that contains a space cannot be written. A result can depend on an environment variable that the fingerprint does not see. And on a slow machine a proof that needs more than 10 seconds reports "cannot run here" although the facility is there.

**A weak proof never produces a pass.** With a proof that always succeeds, the suite starts on a machine without the facility, the launch crashes, and the Checks get no result. With a proof that always fails, the Checks are owed and the commit lane fails on them.

The cost. A proof is only as good as its command. `docker info` shows that Docker answers and says nothing about whether it can pull the image the tests need. A bad proof costs time, since a launch then fails late where it could have been refused early. It never costs correctness.

Example: the API tests of `payouts` start PostgreSQL through Testcontainers, so their suite needs `docker`. On a machine with Docker stopped, `azimuth run` runs `docker info`, lists the Checks as "owed: cannot run here (docker)" and ends with success. In CI the commit lane ends with failure for the same state, because the Checks are owed.

**A place is a facility a step can run from,** for example `cluster` or `public`. The word belongs to a method package. The core knows only facility names. The project supplies how each place is reached.

Example: the claim "a private service answers inside the cluster and has no door from the internet" is one test with four steps.

| Step | Runs from | Role | Expected |
| --- | --- | --- | --- |
| The private service answers a request | `cluster` | Control | 200 |
| The public site answers on its public port | `public` | Control | 200 |
| The private service's port on the same machine | `public` | Measurement | No answer |
| The public host name with a path of the private service | `public` | Measurement | The site's own answer |

Such a test proves a list of closed doors, not the absence of any door. That limit is written on the Check.

Open: how to prove that a place called `public` is truly outside.

### Isolation

**Isolation is a launch mode.** The suite is built and run in a folder that holds only the files on the suite's list.

| Where | Setting |
| --- | --- |
| CI | Always on |
| A developer's machine | Off by default, can be turned on |

**It is purely mechanical.** No agent runs in CI. A test that fails in isolation is run again in the normal checkout, to tell a real fail from an incomplete list.

**What it cannot prove:** files read by absolute path, the network, environment variables. The referee guards those.

### Failed and incomplete results

| What exists for the current fingerprint | State | Next plan |
| --- | --- | --- |
| Pass | Kept | Not run |
| Fail | Owed: failed on these inputs | Skipped locally, run again in CI |
| Nothing: not reached, crash, inputs changed during the run | Owed | Run |
| Nothing: context not applied, whatever the tests did | Owed: context not applied | Run after repairing how the condition reaches the components |
| Nothing: a facility is missing | Owed: cannot run here | Not run on this machine |
| A pass and a fail | Owed: contradicted | Run again |

**A known fail still blocks the gate.** A developer can ask for it to run again.

**CI runs a known fail again** so that an environment fault does not stick to a commit. Repeated fails on one fingerprint feed the stability figure.

**A fail never erases a pass on other content.**

## Lanes, gates and the referee

A lane decides what runs now. It never changes what is required or what is owed.

### The four default lanes

Every cell is a project setting. These are the defaults.

| Setting | Local | Commit (CI) | Scheduled (CI) | Rollout |
| --- | --- | --- | --- | --- |
| Starts when | A person or agent asks | A push to a pull request or to main | A timer | A rollout completes |
| Owed Checks on the tree | Run, ranked, within the time limit | Run, all of them | Only expired ones | Not run |
| Known fail on unchanged inputs | Skipped | Run again | Run again | Does not arise |
| `Reuse: never` | Skipped, shown as "runs in CI" | Run | Not run | Run for the new deployment |
| Kept Checks run again | None | None | Older than N days | None |
| Challenges | Skipped | Skipped | Owed ones | Not run |
| Checks on a running system | Listed only | Listed only | Expired ones | All, for the new deployment |
| Isolation | Optional | Always | Always | Does not apply |
| Results | Local | Reference | Reference | Reference, attributed by the server |
| Gate | None. An increment may end with owed Checks | Merge needs no owed Check on the tree | None | None |

**The commit lane runs `azimuth lint`, then `azimuth structure lint`.** Example: a pull request of the payouts product makes `ApprovePayout` call a method of `RefundPayout` inside a managed folder. `azimuth lint` passes, `azimuth structure lint` reports the reference, and the merge stops.

**CI uses selection too, from the server rung on.** There is no mandatory full run on merge.

**On the core rung CI reads no stored result.** It treats every Check as owed and runs all of them.

|  | A developer's machine | CI on the core rung | CI on the server rung |
| --- | --- | --- | --- |
| Reads stored results | yes, its own | never | yes, reference results from the server |
| Runs | owed Checks | every Check | owed Checks |
| A fake pass in the store | fools that machine | has no effect | cannot be written without CI's credential |

A store restored from the CI system's cache would carry unsigned files into the one place a person relies on before a merge, and code under test runs in that job and can write files. Ignoring the store keeps the sentence "it can fool only that machine" true.

The cost. On the core rung, selection saves time only on a developer's machine. CI takes as long as a full run of all Checks, which is what a team has today with its own tests. Shorter CI is a concrete reason to add the server.

Example: a project has API Checks and frontend Checks, and a developer edits one page. On the developer's machine only the frontend Checks run. In CI on the core rung all of them run. On the server rung CI finds reference results for the API Checks on equal fingerprints and runs only the frontend ones.

**The lane is named on the command line, and the lane decides the status the command ends with.**

|  | `azimuth run` | `azimuth run --lane commit` |
| --- | --- | --- |
| Lane | local, the default | commit |
| Reads the store | yes | not on the core rung |
| Ends with failure when | any Check is failed on the current content, whether it ran now or is a known fail, or is still owed because its launch gave no result | any Check is failed or owed |
| Ends with success when | the rest is kept, or owed for a reason this machine cannot fix: cannot run here, runs in CI | every Check is kept or passed now |

Nothing is detected from the environment. A wrong guess would make a CI job trust the store, silently. The default is the lane for a desk, and the CI job asks for the commit lane. Anyone may run the commit lane on their own machine as a rehearsal of CI, and its results stay local results.

**`azimuth run --all` runs every repository it can see, in the local lane.** Without `--all`, `azimuth run` plans and runs only the Checks of the areas of its own repository. With it, any repository of the project runs the Checks that this repository plans and the Checks that each repository named in `.azimuth/checkouts.toml` plans, each in its own repository's folders, under the pin of the model. Each result goes into the local store of the repository that plans its Check, so status in either repository sees it. A repository of the project with no entry is skipped, and the run prints it as "not read here". `--all` belongs to the local lane. `--lane commit` with `--all` is a wrong argument and ends with status 2, because the commit lane judges one repository.

Example: a folder holds worktrees of `payouts` and `payouts-cli` on the branch `instant-payouts`, and `payouts` names `payouts-cli = "../payouts-cli"`. `azimuth run --all` in `payouts` runs its xUnit suites and the Cargo suite of `payouts-cli`, keeps each result in its own repository's store, and status in either worktree shows both.

**A run never stops at the first failure.** It runs everything the lane planned and then reports every Check with its state. A build failure, crash, missing facility or context not applied stops only that launch; the next condition of the same suite still runs.

**The status follows the state of the tree, never what happened to run this time.** A second run on unchanged content runs nothing, shows the known fail, and ends with failure again.

**In the local lane success is defined, and everything else is a failure.** A Check that is still owed after the run because its launch gave no result ends the run with status 1. That covers six cases: the suite did not build, the launch crashed, the adapter did not start, an input changed during the launch, a marker in source matched no listed test, a marked test was skipped or not run. Context not applied adds one more case.

The status is 1 and not 2, because the command did its job: it ran what it could and reported every Check with its state. The tree is what is not fine. A missing adapter is not a missing facility. A facility may truly be absent on a machine, and the adapter is pinned in the repository, so one restore command brings it to any machine.

The cost. A Check with one skipped test fails the local lane on every run until somebody removes the skip or the marker. And one passing hiccup, such as a container that did not start, fails a run that would pass a minute later.

**From the second increment a launch has a time limit, and the core stops the whole group of processes.** A launch is a tree of processes, and killing only the adapter leaves the rest alive.

| Step | What the core does |
| --- | --- |
| Start | starts each adapter and each proof in a process group of its own |
| At the limit | asks the whole group to stop, with SIGINT, the signal of Ctrl+C |
| After a fixed grace | kills the whole group, with SIGKILL |
| Outcome | `launch` gets a fifth word, `timed out`. The Checks of the launch have the reason `no result`, and the run ends with status 1 |

The request and the report do not change. An adapter has one duty: when it is asked to stop, it writes no report and exits. It passes the signal on to nobody, because every process of the group already has it. A launch that timed out gives no result for any of its Checks, also for tests that had finished, as for a launch that crashed. The grace is one fixed number, 10 seconds to start with.

**The stop is SIGINT, because a runner is built for Ctrl+C.** A person who stops a test run presses Ctrl+C, and the terminal sends SIGINT to every process of the group. Measured in November 2026 on macOS: after SIGINT the Playwright runner ran its teardown and stopped its web server, and everything was gone in about a second. After SIGTERM it did neither, and the server lived on. That server is in a process group of its own, so the kill after the grace does not reach it. `dotnet test` alone ignored a SIGTERM for 15 seconds and ended at once on a SIGINT.

**A stop promises no clean-up.** The .NET test host ends at once on either signal and runs no dispose of a test or of a fixture. The core cannot reach a container started through Docker, which is a child of the Docker daemon. So a container goes away only when what started it also removes it. Testcontainers does that with a reaper of its own, about ten seconds after the test process is gone, and a plain `docker run` leaves it. The core also cannot reach a process that leaves the group on purpose.

**When the CLI itself is asked to stop, it stops its launch first.** A launch is in a process group of its own, so the Ctrl+C of a terminal reaches the CLI and not the launch. On SIGINT or SIGTERM the CLI stops the running launch as it does at the limit, with SIGINT to the group, the grace and the kill, and then ends with a failure. Nothing of that launch is stored. The CLI does the same on SIGHUP, which comes when its terminal goes away.

The cost. A long launch that is stopped at the limit loses every test that had passed. A partial report written while being stopped would save them, and it would make every adapter harder to write and be the least trustworthy report. A process that ignores SIGINT gets only the kill, for example a command that a shell started in the background.

Unmeasured: the length of the grace, the same signals on Linux, whether the stack that browser tests start through a .NET Aspire AppHost removes its database container when it is stopped, and the same mechanism on Windows, where a job object takes the place of a process group.

Example: for a journey of the payouts product the adapter starts the Playwright runner, which starts a browser and the application host, which starts `api`, `website` and a database container. If only the adapter were killed, the stack would keep its port, and every later launch would stop because the port is taken.

**The time limit of a launch is one optional number per suite in the project file.** The key is `time_limit_minutes`, a whole number, and the default is 30. A value below 1, or one that is not a whole number, is a reading error, because a limit of zero stops every launch at once and can only be a mistake. The clock is wall time from the start of the adapter to its exit, so it includes the build. A proof keeps its own 10 seconds. The adapter is not told the number, and the runner's own limits stay the runner's business.

It is not the time limit of a lane. That one is a budget for planning and decides which owed Checks fit into a run. This one is a backstop against a launch that hangs, so it should be generous.

The cost. One number covers a launch of one test and a launch of the whole suite, so it never says that a test became slow. Somebody guesses it: too low gives a false `timed out` on a slow CI runner, and too high wastes that long on every hang. Raising it is an edit of the project file, so class D.

Example: the journey suite of `payouts` sets `time_limit_minutes = 20`. The stack may take up to 180 seconds to start by its config, and then the journeys run. A launch still alive after 20 minutes is stopped and reported as `timed out`.

**The core holds the runner's output back and prints it only for a launch with trouble.** Trouble is a launch that crashed, timed out or failed its build, or one with a failed test. Then the output of that launch is printed whole on standard error, after the launch ended. A launch where every test passed prints none of it. The core prints one line when a launch starts and one when it ends, so a long launch does not look like a hang.

While a launch runs, the core writes the held output to a file under `.azimuth/`, and removes the file after a launch with no trouble. A long suite writes a lot, and memory is the wrong place for it. If the core itself is killed, the file is what remains. With `--json` the rule is the same: standard output holds the one document, and the held output goes to standard error.

The cost. During a long launch nothing moves on the screen after the start line. A person who wants to watch the runner starts it by hand.

Example: the API suite of `payouts` prints several hundred lines of build and test output. On a run where, for example, all 20 Checks pass, a person sees the two lines of the launch and the result. When one test fails, the whole output of that launch follows, with the assertion message in it.

Example: an agent leaves a syntax error in a test file of the API test project of `payouts`. The project compiles every `.cs` file in its folder, so the build fails and every Check of the suite stays owed. If `azimuth run` ended with 0, a loop of "edit, run until green" would stop there with nothing proven.

The cost. A CI job written without the flag runs the local lane, which passes with owed Checks. `azimuth init` prints the CI line with the flag, and the hand over step of the default skill runs the commit lane, so a person sees its outcome before a merge.

**Cost is measured.** Durations are stored and feed ranking and time limits.

What is stored is the duration of each test, in its result. The duration of a launch also holds the build and the start of what the tests need, and no test's duration holds that time. `run-1` prints it for each suite. It is stored from the increment that first reads it, because a result belongs to one Check and a launch covers many.

### Outside the lanes

**On request.** Anyone may run a named Check or Challenge wherever its facilities exist.

**The merge gate is a gate, not a lane.** It needs no owed Checks except those that run against a deployment. Which results it counts is stated under "The merge gate".

**A release has no gate of its own.** The core computes the status a release would have. The project decides whether that blocks the pull request.

### The referee

**The referee is a setting, not a mechanism.** Any lane that runs kept Checks again acts as one. By default the scheduled lane runs kept results older than N days.

**It compares outcomes only.** It records nothing and isolates nothing.

**A contradiction is a kept pass and a fail on an equal fingerprint.** The Check is run again to tell three causes apart.

| Cause | Meaning |
| --- | --- |
| Unstable | The test gives different outcomes on equal inputs |
| Environment | The outcome depends on the machine |
| Miss | An input was missing from the list |

**A contradicted fingerprint has no valid result.** The server answers "contradicted" for it, and `azimuth sync` removes local copies.

**A wrong keep can live for one referee period at most.** The period is a project setting.

**Stability is computed only in the server.** Misses are counted per provider and per structure profile.

## Challenges

A Check asks whether the code does what the Scenario says. A Challenge asks whether the Checks would notice if it did not.

### How a Challenge differs from a Check

|  | Check | Challenge |
| --- | --- | --- |
| Result | Pass, fail | Clean, findings, inconclusive |
| Inputs | Its own list | Its declaration, the tool and its version, the fingerprints of its selected Checks |
| Kept when | The fingerprint is equal | Every selected Check's fingerprint is unchanged |
| Who runs it | The suite's adapter | A tool from a method package |
| Lanes | All | Scheduled, or on request. Never local by default |
| When owed | Blocks the gate | Blocks nothing. The Requirement shows "Checks not challenged for the current code" |
| When it has findings | Does not apply | Blocks the review until each finding has a disposition |

**A Challenge never produces or changes a Check result.** Everything it runs on changed code is thrown away.

**The validity rule is strict on purpose.** A change in a shared unit makes many Challenges owed. The scheduled lane absorbs that cost.

**A free validation.** A Challenge that changes a file none of its selected Checks depend on is a finding at planning time. No Check could ever notice it.

### Challenges and reviews

**The Checks part of a review needs a valid Challenge result for the fingerprint it reviews.** If the Challenge is owed, it runs on request first.

**A finding that arrives later reopens the review.** The Requirement then shows its review as awaiting disposition.

### Family A: attack the Checks

The tool changes something on purpose and sees whether a Check notices. A finding says the Checks are weak. The code may be fine.

| Type | What it changes |
| --- | --- |
| Code mutation | Operators, conditions, return values |
| Body removal | A whole method body is replaced by a default return. Cheap. It catches code that runs but is never verified |
| Configuration mutation | Chart values, policies, settings |
| Unverified code search | Nothing. It lists code in the Check's own operation that no selected test runs |

**Varying unstated context keys to find a missing condition is left for Challenges.** It gives no ordinary evidence for a Scenario's condition. Open: which deployment observation supplies those values, what counts as a finding, and when this Challenge is owed again.

### Family B: attack the code

The tool searches for an input or a path that breaks the claim. A finding says the code is wrong and the Checks missed it.

| Type | How it searches |
| --- | --- |
| Generated inputs | Many random or guided inputs against the Scenario's rule |
| Differential | The same generated input goes to two implementations, and the answers are compared |
| Source analysis | A static search for a path the reviewed reasoning missed |
| Agent search | An agent reads the code and the Checks and tries to write a failing test |
| Disturbed surroundings | Time zone, clock, test order, a slow or failing dependency |

**A finding against the code counts only as a reproducible failing test.** An agent's opinion is not evidence.

**When that test is added to the tree and marked, the ordinary Check rule turns it into a fail.** So there is one mechanism.

**A tool that cannot produce such a test reports a lead.** A lead is shown and blocks nothing.

### Control and Challenge

A control is a hand-picked wrong variant that must be noticed, and it runs every time. A Challenge searches for wrong variants nobody picked, and it runs on a schedule.

Example: a script in `payouts-deploy` holds, for example, a dozen hand-picked rewrites of the deployment chart, such as `ClusterIP` to `LoadBalancer`. Those are controls. A configuration mutation Challenge would search for such rewrites.

Unmeasured: how long mutation takes on component tests that start a database container.

## Results and the server

Results are never committed. They live in a folder of the working tree that git ignores, and in the server.

### Two stores

|  | Local cache | Server |
| --- | --- | --- |
| Nature | A true cache. Anything in it may be deleted | The central store. Results are kept as evidence |
| Form | Plain files in a folder of the working tree that ignores itself. No index and no database | Records keyed by project, Check id and fingerprint. Provenance is in the value |
| Holds | Results, bundles, input lists | Results, commit records, input lists, observations |

**Layout of the local cache,** as an example:

```
<worktree>/.azimuth/
  .gitignore                                                     contains *
  outbox/<record-digest>.json                                    written by the session, waits for azimuth sync
  graph/<area>/                                                  the cache of the graph builder that reads the area

<shared git directory>/azimuth/
  cache/results/<check-id>/<record-digest>.json                  one file per result
  cache/records/<record-digest>.json                             a record that is not the result of a Check
  cache/bundles/
  cache/inputs/<list-digest>.json
  unsent                                                         digests of records not sent to a server yet
```

**The core needs nothing installed beside it: no database, no service and no runtime.** It must run in other people's CI. It is one file, and a short fixed list of crates is compiled into it: `serde_json`, `toml`, `sha2` and `unicode-normalization`. Adding a crate is a change of this document.

The cost. Each crate is code in the judge that nobody on the team has read, and each brings its own dependencies. `Cargo.lock` fixes the versions, and it does not make them reviewed.

**One fingerprint may hold several results,** for example a pass and later fails.

**A stored result is a record of the format `result-1`.** It has the outer fields of every record, which are described under "Records and the server".

| Outer field | In a result |
| --- | --- |
| `format` | `result-1`. Kind and version in one name |
| `actor` | `this machine`, until a session can name itself. Identity begins at the server rung |
| `at` | the time, as UTC text with microseconds, such as `2026-11-16T14:05:36.842113Z` |
| `subjects` | one entry: the Check, with `kind`, `name` and the `digest` of its claim. `kind` is the fixed word `check` |
| `body` | the fields below |

| Field of the body | Holds |
| --- | --- |
| `outcome` | `passed` or `failed`. Nothing else is stored, because a crash or a skipped test gives no result |
| `fingerprint` | one digest, written with its scheme |
| `parts` | the digests of `claim`, `files`, `environment` and `method` |
| `parts` under `parts-2` | for a Check that a graph builder reads, the digests of `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `environment` and `method`, and of `floor` for the floor Check |
| `tree` | `base`, the tree id of the commit, and `edits`, one line per path that is edited, new or deleted. A line holds `path`, and either `mode` and `id` or `"deleted": true` |
| `method` | `schemes`, `object_format`, and `adapter` with `name` and `version`. `schemes` holds the schemes that produce the fingerprint, `file-1`, `parts-1` and `text-1`, sorted by name. `record-1` is not among them, because it says how a record is stored |
| `method` with a graph builder | also `providers`, each with `name` and `version`, and `rust_analyzer` where its graph names it, and `profiles`, each with `area` and the object ids of its files |
| `tests` | every enrolled test with `name`, `outcome` and `duration_ms` |
| `where`, `commit` | this machine or the reference environment, and the commit |

**A result also keeps its launch's condition and collected component reports.** `result-1` gains `condition` and `components` in its body, with the request's condition and the adapter report's collected reads. `azimuth check show` exposes them as the same added fields of `check-1`; its text lists the mapped values, their sources and read times. This includes unstated keys. `run-1` exposes the reads too, so a launch that gives no result can still be inspected in that command's output. A launch with no result still stores no result record.

The cost. The same launch's reports appear in each of its Check results. A failed application can be inspected after the command only if its output was kept.

Example: the result of `payout-is-sent-at-once` keeps `payouts.instant=true` from Azimuth and the unstated `payouts.region=no` from configuration. Another machine's result can show a different region without a different condition.

`edits` is not the list of input files. The inputs are `base` with `edits` applied, and that list is never stored. Without a provider every file of the repository is an input, so the tree the run saw is the list. A provider later adds a field that names its narrowed list.

**One file holds one result and is named by the digest of its own bytes.** The rule is the scheme `record-1`, which names what every record follows: the bytes are the canonical form of RFC 8785, and the file name is their SHA-256 as 64 lowercase hex characters, followed by `.json`. A file whose bytes do not match its name is unreadable and counts as absent.

**Only the two roots are fixed:** the outbox in the worktree and the store in the git directory. The folders below them are an example, and Azimuth's tests find a record by reading files, never by path.

The server keeps the same file, byte for byte. So `result-1` is a promise to the server rung too. After a new number, old evidence stays in the old format.

The cost. The name catches a damaged file and not a forged one: whoever rewrites a record can rename it. The core writes the canonical form itself, with no library. That stays small, because a record holds only whole numbers and text. And `actor` holds a fixed text until a later increment decides how a session names itself.

Example: a pass in `payouts` with one edited file. The test name is invented, and the digests are cut short.

```json
{ "format": "result-1",
  "actor": "this machine",
  "at": "2026-11-16T09:23:28Z",
  "subjects": [ { "kind": "check", "name": "another-service-is-refused",
                  "digest": "text-1:9f3a…" } ],
  "body": {
    "outcome": "passed",
    "fingerprint": "parts-2:5c1e…",
    "parts": { "claim": "text-1:9f3a…", "tests": "parts-2:2b9c…",
               "operation": "parts-2:77b0…", "helpers": "parts-2:c41d…",
               "global": "parts-2:06e5…", "other": "parts-2:a8f2…",
               "environment": "parts-2:0d42…", "method": "parts-2:e8a1…" },
    "tree": { "base": "c21a…",
              "edits": [ { "path": "src/Auth/CallerAuthentication.cs",
                           "mode": "100644", "id": "file-1:a3f9…" } ] },
    "method": { "schemes": ["file-1", "parts-2", "text-1"], "object_format": "sha1",
                "adapter": { "name": "azimuth-xunit", "version": "0.2.0-alpha.1" },
                "providers": [ { "name": "azimuth-graph-dotnet", "version": "0.2.0-alpha.1" } ],
                "profiles": [ { "area": "api", "files": ["file-1:6d17…", "file-1:f20b…"] } ] },
    "tests": [ { "name": "CallerAccessTests.Refuses_another_service",
                 "outcome": "passed", "duration_ms": 412 } ],
    "where": "this machine", "commit": "3e1f…" } }
```

The example is spread over lines to be read. The stored file is the canonical form, on one line with sorted keys.

**Nothing is committed.** The folder holds a `.gitignore` that contains `*`. The repository's own ignore rules need no change, and a record cannot be committed by mistake.

Whichever command first creates the folder writes that file.

**The folder is in the working tree because agents write there.** Agent sandboxes normally allow writes only inside the working directory. A folder in the home directory or inside `.git/` would need extra permissions in every agent setup.

**The outbox holds records that a session wrote and `azimuth sync` has not moved yet.** A session always writes to the outbox of its own worktree, because that is the one place every sandbox lets it write. Every command that creates a record then tries to sync at once. Where the session is not allowed to write the store, the record stays in the outbox. The CLI reports how many records wait.

**A worktree deleted with unsynced records loses them.** The damage is limited: a lost review is owed again, and nothing is certified wrongly. A harness that removes a worktree runs `azimuth sync` first.

**Local records live in two places, each written by whoever can.**

| Place | Who writes it | Survives the removal of a worktree |
| --- | --- | --- |
| The outbox, an ignored folder inside the worktree | the session, sandboxed or not | no |
| The store, `azimuth/` in the clone's shared git directory | `azimuth sync`, run outside the sandbox | yes |

**The store is a plain directory.** The CLI asks git where the clone's shared directory is and keeps its files in `azimuth/` inside it. Every worktree of the clone sees the same store. Git never commits that directory, never copies it on clone and never cleans it. No notes, refs or git objects are used: records travelling through git would be a second source beside the server, and anybody who can push could write any record.

**Reading uses both places.** A sandboxed session can read the store even where it cannot write it.

**A result is kept in the store of the repository that plans its Check.** Under `azimuth run --all` a result of a Check of another repository goes into that repository's store, and status reads it there when an entry of `.azimuth/checkouts.toml` names its checkout.

**No command empties the store.**

| Situation | What happens |
| --- | --- |
| A record written in a format this version cannot read | it counts as absent, so its Check is owed. `azimuth status` says in one line how many such records it skipped |
| A file whose bytes do not match its name | it counts as absent and is counted with the skipped records. The number means the files in the store that this version did not use |
| A person wants a clean start | they delete the store's folder. Every Check is then owed, and nothing else changes |
| A known fail should run again | `azimuth check run <id>` |

Nothing needs such a command: after an upgrade the old records are skipped by rule, and a stuck result is run again by id. It would also be the wrong habit to make easy. Without a server an empty store only costs time. With a server the store also holds records that are not synced yet, and emptying loses evidence. An emptied store cannot hide a failure: a known fail becomes an owed Check, and the next run fails again.

The cost. The store grows and nothing shrinks it. The growth is small, because a tree is stored as a commit's tree id plus the entries that differ from it, and a result is a few lines.

**`azimuth sync` always has a local step.** It moves records from the outbox into the store. What it does next depends on one fact: whether the project's configuration names a server.

| What the project and the machine have | What `azimuth sync` does |
| --- | --- |
| No server address | the local step, and nothing else |
| A server address, and this machine is signed in | the local step, then it sends unsent records and brings down the records of others |
| A server address, not signed in | the local step, then it says how many records wait and that a login is needed |
| A server address, server unreachable | the local step. The records wait for the next run |

**No rung is declared anywhere.** A rung describes what a team has set up. A declared value could disagree with reality, and a line in the tree must never grant anything. The store marks each record as sent or not sent, so on the day a server address appears the first sync sends everything that waited.

**The rule about worktrees holds on every rung,** because sync always has a local step: a harness runs `azimuth sync` before it removes a worktree.

Example: a Codex reviewer in a `payouts` worktree runs `azimuth work update` under the workspace sandbox. The record lands in the worktree's outbox. The coordinator, which is not sandboxed, runs `azimuth sync` when the worker finishes, and only then removes the worktree.

Measured on 2026-11-15 with Codex CLI 0.167.0: under its workspace sandbox a command may write the working tree and read `.git`, and it is denied a write inside `.git` and a `git commit` in a linked worktree. Unverified: whether a sandboxed session in a linked worktree may write the shared git directory under Codex, and how the Claude Code sandbox behaves there.

### Where the files live

**What a person reads and reviews is visible and tracked. What a machine writes for itself is hidden and never tracked.**

| Place | Tracked | What is there |
| --- | --- | --- |
| `azimuth/project.toml`, the project file, in the model repository only | yes | the topology: repositories, areas with the repository each names, components, reference environments |
| `azimuth/execution-context.toml`, beside the project file | yes | product keys, their types and the components that must read them; no values |
| `azimuth/capabilities/<capability>/, with README.md, intent.md, realization.md and verification.md` | yes | Requirements, Scenarios, terms, roots, choices |
| `azimuth/mechanisms/<name>/`, with the files of a capability | yes | mechanisms: Requirements, Scenarios, roots, choices, Checks |
| `azimuth/patterns/<name>/`, with the files of a capability | yes | patterns: terms, Requirements, Scenarios, claims |
| `azimuth/changes/<name>/` | yes | `proposal.md`, `sources/`, and `plan.md` when the change needs a plan. Finished ones move to `changes/finished/<date>-<name>/` |
| `azimuth/initiatives/<name>/` | yes | `initiative.md`, `decisions.md`, `map.md` and `sources/`. A child initiative stands here too, at any depth |
| `azimuth/views.toml` | yes | the views of the project, each with its name, generator and output |
| `azimuth/views/` | yes | the committed views, each with its read log |
| `azimuth/repository.toml`, in every repository, the model repository too | yes | `model_repository`, the name of the repository that holds the model, `name`, its own name, and the `[[area]]` entries of this repository with their mounts and their structure profiles. Nothing else |
| `.azimuth/` in the worktree | no, ignored by git | the outbox, `checkouts.toml`, the local paths to the other checkouts, and `views/`, the views computed on demand |
| `azimuth/` inside the clone's shared git directory | no | the store that `azimuth sync` fills |
| the home directory | no | the credential for the server |

**The model is everything a team writes in Azimuth's form: its capabilities, its mechanisms and its patterns.** The model is three sibling folders: `azimuth/capabilities/`, `azimuth/mechanisms/` and `azimuth/patterns/`, each named for what it holds.

**Why the model is visible.** A hidden folder tells a reviewer that its content is tooling. The model is what a person reads to understand the system.

**The project file is TOML.** It has comments, clean diffs and no indentation rules. Every change to this file is class D, as is every edit of the areas in a `repository.toml`. So a person reads them and wants the reason beside the line, which rules out JSON. YAML lets indentation decide meaning and changes the type of an unquoted value silently. The model's own form of headings and `Word: value` lines is made for prose, and this file is nested data.

Its content in the first increment of the core:

```toml
cli = "0.2.0-alpha.1"

[repository]
name = "payouts"
target = "main"

[[area]]
name = "all"
mounts = ["."]

[[suite]]
name = "api-tests"
area = "all"
path = "tests/Api.Tests"
adapter = "dotnet azimuth-xunit"
marker = '[Trait("Check", "<id>")]'
needs = ["docker"]

[[facility]]
name = "docker"
proof = "docker info"
```

| Key | Holds |
| --- | --- |
| `cli` | the one exact CLI version |
| `repository` | in the first increment: the name of this repository and its target branch. From the change of several repositories: see below |
| `area` | in the first increment: a name and the folders and single files it mounts. From the change of several repositories: see below |
| `suite` | a name, its area, its folder, the command of its adapter, its marker form, and the facilities it needs. Optionally `marker_key` and `about` |
| `facility` | a name and its proof command |

The adapter's command in the example is a placeholder.

**Projects of several repositories change the form of the project file and add `azimuth/repository.toml`.** Every repository holds `azimuth/repository.toml` with two keys: `model_repository`, the name of the repository that holds the model, and `name`, its own name. Besides these two keys it holds only `[[area]]` entries, each with `name` and `mounts`, paths from that repository's root. An entry may also hold `profile`, see Project topology. The areas of this repository are declared by name in the project file and mounted here. The model repository is the one whose `name` equals its `model_repository`. It alone holds the project file. The name of the model repository stands for the project until a server gives a project an id of its own.

```toml
model_repository = "payouts"
name = "payouts-cli"

[[area]]
name = "cli"
mounts = ["."]
```

**The project file lists every repository as `[[repository]]`, each with `name` and `target`, and each `[[area]]` names its own with `repository = "<name>"`.** It holds no mounts. The mounts of an area are in the `repository.toml` of the repository it names, as paths from that repository's root. A suite's `path` is counted from the root of the repository its area names, as the mounts are. The single table `[repository]` is no longer read. The topology stays in the project file, because a Check names its suite, and lint in the model repository must check that name without the other checkouts.

| Reading error | Message |
| --- | --- |
| An area that names no declared repository, a repository declared twice | names the area or the repository |
| A project file in a repository that is not the model repository, a model repository with no project file | names the repository |
| A `model_repository` that names no declared repository | names both |
| The single table `[repository]` | the table is no longer read. The message shows the new form: one `[[repository]]` for each repository and `repository = "<name>"` in each area |
| `azimuth/repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML | names the file and the key |
| An area in a repository's `repository.toml` that the project file does not declare for that repository | names the area and the repository |
| An area that the project file declares for a repository, with no entry in its `repository.toml` | names the area and the repository |
| `mounts` in the project file | the key is no longer read there. The message names `repository.toml` |

Lint finds the two mismatches of an area in the repository whose `repository.toml` is concerned, because that repository reads the project file from its model checkout. Overlapping mounts, and a suite whose `path` lies outside the mounts of its area, are found in the repository that holds the mounts.

Example: the payouts project has the repositories `payouts`, which holds the model, `payouts-cli` and `payouts-deploy`. The top of `payouts` holds only two folders, `azimuth` and `backend`, so its one area places every file, the model included.

```toml
cli = "0.3.0"

[[repository]]
name = "payouts"
target = "main"

[[repository]]
name = "payouts-cli"
target = "main"

[[repository]]
name = "payouts-deploy"
target = "main"

[[area]]
name = "api"
repository = "payouts"

[[area]]
name = "cli"
repository = "payouts-cli"

[[area]]
name = "deployment"
repository = "payouts-deploy"
```

The `repository.toml` of `payouts` holds the area `api` with the mounts of the two folders. The one of `payouts-deploy` holds `deployment`.

```toml
model_repository = "payouts"
name = "payouts"

[[area]]
name = "api"
mounts = ["azimuth", "backend"]
```

```toml
model_repository = "payouts"
name = "payouts-deploy"

[[area]]
name = "deployment"
mounts = ["."]
```

`payouts` holds the project file. `payouts-cli` holds no project file. If the CLI later moves into `payouts`, the area `cli` says `repository = "payouts"` in the project file and mounts `["cli"]` in the `repository.toml` of `payouts`, and `payouts-cli` leaves the list of repositories. Nothing overlaps, because `api` mounts only `azimuth` and `backend`. When `payouts-cli` only adds a folder to `cli`, nothing outside `payouts-cli` changes.

**Execution contexts add components to the project file and `starts` to each suite.**

| Table or key | Holds |
| --- | --- |
| `[[component]]` | `name`, unique in the project; `areas`, the names of the areas it is built from; `report`, optional, the absolute path under its existing door where its report is exposed; `sides`, optional, the names of its component sides |
| `starts` on `[[suite]]` | the names of the real components it starts, including hosts inside the test process. Omitted means `[]` |

A component with an empty `areas` is a reading error.

**A component with no `report` reports no applied context.** An external component has none. The Collector reads no report from it, and a condition on a key that only such a component would apply never matches. A key listed only for components with no `report` is a lint finding, whether or not a `Context:` line names it, because no launch can apply it.

Example: `bank` declares no `report`, and `bank.sandbox` is listed only for `bank`. Lint reports the key even when no Scenario names it in `Context: bank.sandbox=true`.

Example: a payouts project adds these tables and this suite field:

```toml
[[component]]
name = "api"
areas = ["api"]
report = "/internal/azimuth"

[[component]]
name = "website"
areas = ["website"]
report = "/internal/azimuth"
sides = ["browser", "server"]

[[suite]]
name = "website-tests"
area = "website"
path = "website/tests"
adapter = "npx --no @azimuth-sh/playwright"
marker = "@check:<id>"
starts = ["api", "website"]
```

**A key belongs to the product, and `execution-context.toml` declares it without a setting name.** Its name is lowercase segments joined by dots. A segment starts with an ASCII lowercase letter and continues with ASCII lowercase letters, digits or hyphens. Azimuth reads no component in the name. Each key is a table at its dotted name. No key is the beginning of another key at a segment boundary.

| Key in the table | Holds |
| --- | --- |
| `type` | `boolean`, `one of`, or `number`. Free text is not a key |
| `values` | for `one of` only, a nonempty list of distinct strings; a condition must name one of them |
| `components` | a nonempty list of the components that must read this key |

Example:

```toml
[payouts.instant]
type = "boolean"
components = ["api", "website"]

[payouts.region]
type = "one of"
values = ["no", "se"]
components = ["api"]
```

**A project with no contexts needs neither this file nor a component declaration.** An absent file and an empty file both declare no keys. `azimuth init` writes no `execution-context.toml` and no components, and leaves `starts` omitted. It cannot guess product keys, mappings or topology from tests.

**Every change to `execution-context.toml` is class D, as is a change to `starts` in the project file.** `azimuth change diff` names the file as the reason. Keys and topology are held together by lint, not by the library reading either file.

The cost. One key needs a declaration here and a mapping in every component that reads it. A feature deliberately switched component by component needs several keys, one for each set switched together.

Example: `payouts.instant` is listed for `api` and `website`. It cannot mean true in one and false in the other. A team that switches its page before its actions declares separate product keys for those two promises.

**A key has one value in a component at a time, for every request it serves.** A value that differs between concurrent requests is not context. Its Scenario arranges the value in its setup, keeps any condition of its Requirement, and has no `Context:` for that value. The change that makes a key vary between requests also retires it.

**A retired key leaves in one change with the conditions that name it and the mappings in the components.** The Scenario for the behavior that stays drops the condition, and its Checks are owed. The Scenario for the behavior that leaves goes with its Checks. Lint holds undeclared keys in `Context:`, undeclared components listed for a key, and keys listed for no component. It cannot see mappings inside code; a mapping left behind reports a key the component is not listed for. A result without the retired key still needs provenance and a fingerprint that apply to the release; retiring a key widens no result to code it did not run on.

The cost. Retiring a widely used key is one large change. Only review catches a value that has begun to vary between requests while its declaration remains.

Example: `payouts.instant` becomes a rollout for one user in ten. The change removes its declaration and mappings. The Scenario of `payout-is-sent-at-once` arranges a user who gets instant payouts in its setup and keeps its Requirement's other conditions. Its Checks run again.

The cost. Later content, such as components and reference environments, nests deeper, and TOML gets wordy there.

**The cost.** Two folders with nearly the same name in one repository. Lint refuses a tracked file under `.azimuth/`.

Example: after adoption, `azimuth/` in `payouts` holds the project file, the model, and `initiatives/instant-payouts/` with its `initiative.md`, `decisions.md`, map and snapshots. The first change adds `changes/<name>/proposal.md` and the first `intent.md`. Local paths to other checkouts that stood in a git-ignored file under `azimuth/` move to `.azimuth/checkouts.toml`.

### The commit record

The server keeps one commit record per CI run on a commit.

| Part | Used for |
| --- | --- |
| The commit and the digest of the whole tree | The search key for `azimuth sync` |
| Per Check: the fingerprint, the state, the result it points to | The candidates a developer verifies. What stood and what ran |
| Per Check and per method: the digest of the input list | Lists to download. Comparing methods |
| The ranking used and the order Checks ran in | Scoring the ranker |
| Durations, launches, facility results | Cost for the next plan |
| Enforcer results | Which structure rules held |
| Environment facts, provider and structure profile versions | Part of the fingerprint. What changed between runs |

**Each Check has one of four states in a commit record.**

| State | Meaning |
| --- | --- |
| Kept | An earlier result stood and the Check did not run |
| Run, was owed | No valid result existed, so it ran |
| Run again | A valid result existed and it ran anyway. The entry records whether the two agreed |
| Owed | Not run, with the reason |

**An entry points to one specific result,** not only to a fingerprint.

**A commit record cannot cause a wrong keep.** `azimuth sync` uses it only as a list of candidates. Each candidate must still match the developer's own tree.

**Records of commits that never reached main may expire.**

### Reference environment

**A project declares a list of reference environments in the model repository.** Each is a CI image. A reference result is a result from any of them. The environment is an input of the fingerprint, so results of two environments never mix. Changing the list is a change of rigor that a person accepts. A Check passes the gate with a result from any listed environment that can run it, so two environments with the same facilities must be equally strict.

Example: `payouts` lists the CI image of `payouts` with .NET, Node and Docker, and a CI image for the repository `payouts-cli` with the Rust toolchain.

| Result from | Counts on |
| --- | --- |
| A reference environment | Every machine |
| A developer's machine | That machine only |

**The merge gate counts reference results.** It counts a local result only where the Check cannot run in any reference environment and a person accepts that part. The status of a release or a deployment counts only reference results.

**A Check that passes locally and fails in the reference environment on equal inputs depends on the environment.** That is reported.

Open: which environment facts a suite declares.

### Commands

Commands are grouped by noun.

| Command | Does |
| --- | --- |
| `azimuth login` | Signs a person in to the server named in the repository's configuration |
| `azimuth logout` | Removes the credential |
| `azimuth sync` | Sends local records to the server and brings the records of others for the current tree into the local cache. Results, reviews and work records all travel this way |
| `azimuth check show <id>` | Shows one Check's state and the reason |
| `azimuth change page` | Renders a page of the change in progress, see The `change page` command |

**A command with no noun acts on the whole tree. A command with a noun acts on one named thing.**

| Command | Acts on | Does |
| --- | --- | --- |
| `azimuth run` | the whole tree | runs a lane: it plans and runs what is owed |
| `azimuth check run <id>` | one named Check | runs it on request, also when it is kept or a known fail |

A lane is wider than Checks. Later it also runs Challenges and the start-up guard. `azimuth check run` with no id is an error, so nobody has two ways to say the same thing. `azimuth check run <id>` runs a Check of another repository in that repository's checkout, and its result goes into that repository's store. When no repository read here marks the Check and `.azimuth/checkouts.toml` names no checkout of a repository that has suites, the command runs nothing, names each such repository with the line to add, and ends with status 2. `--all` on `azimuth run` and on `azimuth lint` widens the command from this repository to every repository of the project that `.azimuth/checkouts.toml` names.

**The `structure` commands act on the whole tree,** although they stand under a noun. `azimuth structure guide` acts on the areas it names.

| Command | Does |
| --- | --- |
| `azimuth structure lint` | reports what the structure rules find. A finding inside a managed folder fails it, and a finding outside only warns |
| `azimuth structure units` | prints the units the graph builder reports |
| `azimuth structure facts` | prints the facts the graph builder reports |
| `azimuth structure guide <area>...` | prints the kinds and the rules of the structure profile of each area, for the authoring agent, see Guidance on rules |

Example: an agent adds `Payouts/RefundPayout.cs` and runs `azimuth structure units` to see that the file is the unit `slice Payouts/RefundPayout`.

**Five commands are for reviews.**

| Command | Does |
| --- | --- |
| `azimuth status` | shows, for each Requirement, whether its review is current, and why it is owed |
| `azimuth review brief <requirement> [--reviewer <name>]` | prints what the review watches and what the reviewer reads and judges in a round. With `--json` it prints `review-brief-1`. With `--reviewer` it prints that reviewer's next round |
| `azimuth review record <requirement> --reviewer <name> [--model <model> --effort <effort>]` | records one round of one reviewer. It reads the findings as JSON on standard input, and an empty list means accepted. It refuses while an area or a model file that the review watches has an uncommitted change, and after the round limit |
| `azimuth review reopen <requirement> --reason <text>` | opens a current review, or one that the round limit stopped, again, so that its reviewers record another round. A Challenge finding that arrives later reopens it too |
| `azimuth review dismiss <issue> --reviewer <name> --reason <text>` | records an outcome without a fix for one open issue: withdrawn, by the reviewer who raised it, with the reason. It refuses another reviewer. An issue is named by the digest of its record and its number, such as `9f3a#1`. An overrule and a deferral are a person's decisions, recorded from the server rung, see The review loop |

Example: the reviewer of `payout-is-approved-only-by-finance` runs `azimuth review brief`, reads the code and runs `azimuth review record` with one finding. `azimuth status` then shows the review as owed.

**`azimuth review brief` prints what one round reads and judges.**

| It prints | Content |
| --- | --- |
| What the review watches | the parts in the table of When a review is current |
| The questions | the four questions of the code part and the question of the Checks part, see What the reviewer judges |
| `Focus:` | the question that the Requirement adds |
| Rules over the units the review watches | each rule that has a `reviewer_guide`, by its id, its `says` and its `reviewer_guide` |

In a later round it lists only the rules over units that changed since the round before. It also lists the files that changed since the round before and the files of open findings. A finding may name a rule id. The reviewer is not asked to answer the five questions in writing. Each `Focus:` question gets a written answer. An edit of the `author_guide` or the `reviewer_guide` of a rule makes no review stale.

**With `--reviewer <name>`, the round before and the open findings are that reviewer's own.** Without `--reviewer`, the brief is a first round: it lists everything the review watches. Example: `reviewer-1` and `reviewer-2` have each recorded a round, and `reviewer-1` raised an issue in `ApprovePayout.cs`. The brief for `--reviewer reviewer-1` lists `ApprovePayout.cs` as the file of an open finding. The brief for `--reviewer reviewer-2` does not list it, unless it changed since that reviewer's round.

**What a review watches cannot be computed while the graph builder of an area it watches fails.** `azimuth review brief` and `azimuth review record` then stop with status 2 and name the fault, as a `structure` command does. `azimuth status` shows the review owed with the reason `builder failed`. Example: `dotnet azimuth-graph-dotnet` ends with a failure, and `azimuth review brief payout-is-approved-only-by-finance` names `azimuth/structure/api.toml` with the message of dotnet and ends with 2.

**A review watches every area of a component that a suite of its Checks starts, besides the areas that its lines and its tests name.** A setup that registers an owned unit, an implementation of an owned interface and the unit that offers a route that owned code calls can stand in any component that the tests start, and a failed builder hides them. Example: the setup that registers `ApprovePayout` stands in the area `partners`, and `api-tests` starts the component `partners`. The builder of `partners` crashes, and `azimuth review brief payout-is-approved-only-by-finance` names `azimuth/structure/partners.toml` and ends with 2.

**What a review watches cannot be computed either while a repository that holds an area it watches is not read here.** `azimuth review brief` and `azimuth review record` then stop with status 2, name the repository and ask for its checkout in `.azimuth/checkouts.toml`. `azimuth status` shows the review owed with the reason `not read here`. Example: the realization of `payout-is-approved-only-by-finance` holds a `Unit:` line in the area `cli`, which `payouts-cli` mounts. On a machine whose `.azimuth/checkouts.toml` names no checkout of `payouts-cli`, `azimuth review brief payout-is-approved-only-by-finance` names `payouts-cli` and ends with 2. If the review has a recorded round, `azimuth status` there shows it owed with the reason `not read here`, and not `stale`.

Example: the second round on `payout-is-approved-only-by-finance`, after the author fixed one finding in `ApprovePayout.cs`. The money type is shared code, so the review does not watch it.

```text
review of payout-is-approved-only-by-finance, round 2
watches
  payouts/intent.md            the Requirement and its Scenarios
  payouts/realization.md       its entry
  payouts/verification.md      its section
  owned code                   Payouts/ApprovePayout.cs, Auth/ApprovalPolicy.cs
  marked tests                 ApprovePayoutTests.cs
read in this round
  Payouts/ApprovePayout.cs     changed since round 1, open finding 1
questions
  Are the roots complete?
  Does the code follow each choice?
  Does the code do anything the Requirement does not ask for?
  Does the code do what each Scenario says?
  Are the Checks, their controls and their Challenges adequate for the Requirement?
  Focus: can a support agent approve a payout by any other path?
rules over changed units
  one-unit-per-file            Does the slice do one operation?
  to judge: policy-decides-roles   An approval rule lives in the approval policy.
```

**Four commands are for reading, from the widest to the narrowest.**

| Command | Answers | Quiet when |
| --- | --- | --- |
| `azimuth status` | where does the project tree stand? It lists every Requirement that has less than full evidence, with the reason | nothing is incomplete, and then it prints one line |
| `azimuth requirement show <id>` | how does this Requirement stand? Its Scenarios, the Checks under each with their state, its review, its approval | never |
| `azimuth check show <id>` | why is this Check in this state? | never |
| `azimuth change diff` | what did this change do to the model? Added, changed and removed Requirements, Scenarios and Checks, the class of the change, and "rigor lowered" where it applies. By default it compares the branch with its target | the change touches no model file and no test, and then it prints one line |

They run nothing and need no network. They read the tree and the local store. Each has a form for agents with the same content as structured output, so an agent never parses text meant for a person.

Running nothing means starting no test and no adapter. With a structure profile, a reading command starts its graph builder, which only reads code, see What a graph builder gives the core.

**With patterns, the four commands read each use as its assembled Requirement, and they show a pattern as an entry of its own.**

| Command | For a pattern and its uses |
| --- | --- |
| `azimuth status` | names a pattern whose approval or review is owed, with the state of each of its uses, and a pattern that no capability uses. A pattern with nothing owed is not named |
| `azimuth requirement show <id>` | for a use, prints the assembled text: the pattern's statement with each term followed by its filling, the use's own prose, every Scenario, and the Checks under each. Given the id of a pattern's Requirement, it prints the pattern's text with its terms marked and no fillings, and lists its uses with their state |
| `azimuth check show <id>` | for a Check with no prose, names the pattern whose claim it takes |
| `azimuth change diff` | for a changed pattern, names it once, then the uses the change reaches, and every Check with prose of its own under a changed claim |

**`azimuth check show` names the tests of a Check.** It prints two lists, and it starts no launch.

| List | Where it comes from | Its limit |
| --- | --- | --- |
| The marker lines, each with its file and line | The scan of the source | A marker on a class is one line, and it names no test |
| The tests of the result that the command shows, each with its outcome | The record of that result | It is as old as that result, and the command says how old |

The result that the command shows is the one the state rests on: the kept pass, or the fail on these inputs, or, when the state rests on neither, the newest result. The text says which of the three it is. So one output describes one result.

**A result keeps the name and the outcome of every test of its Check, and not only of the failed ones.**

The format `check-1` gains two fields for it, `markers` and `tests`. `failing_tests` stays as it is. Adding a field does not raise the number of a format.

An entry of `markers` holds `file`, the path from the root of the repository, and `line`. An entry of `tests` holds `name`, `outcome` and `duration_ms`, as a result keeps them. A Check with no result has an empty `tests`, and the text says that no result exists yet. A Check with no marker has an empty `markers`.

The cost. Every result grows by the names of its tests. And after an edit that adds a test, the second list lacks that test until the next run. The first list shows its marker at once.

Example: the Check `admin-takes-back-an-approval-right` has three tests in two classes. `azimuth check show` prints two marker lines, one on a class and one on a method, and under the result three names, each with "passed". Without the second list a reader sees a Check that passed and cannot tell that two of its three tests are isolated tests of a validator.

**The structured form is one JSON document, asked for with `--json`.**

| Rule | Why |
| --- | --- |
| The flag is `--json`, on the reading commands, `azimuth lint` and `azimuth run` | one flag with one meaning everywhere |
| With the flag, standard output holds exactly one JSON document, and progress goes to standard error | an agent can parse the output without cleaning it |
| Nothing is detected. Without the flag the output is text, also when it is piped | no behavior is chosen from the environment |
| Every document names its format, as in `"format": "status-2"` | a skill can refuse a format it does not know |
| States and reasons are the same words as in the text output | one vocabulary for a person and an agent |
| A reading error is a document too, with the format `error-1`, the file, the line and the message | the agent learns where to fix without reading prose |

The name of a format is a word and a number, as for a scheme. The number goes up when a field is renamed, removed or changes its meaning.

The cost. Each document is a promise. A renamed field breaks every skill that reads it, so the skills that ship with the CLI must move with it.

**Text for a person is not a promise.** Only the JSON documents and the statuses are. A test of the text output looks for the facts a behavior names, such as a number, and never for a whole line.

**A field with nothing to say is absent, and `null` is never written.** The rule holds for every document and every record. A record is named by the digest of its bytes, so two ways to say one thing would be two records for one fact.

The cost. A reader cannot tell a field that does not apply from a field this version does not know. So a reader must not expect an optional field, as it must not fail on an unknown one.

**A list in a printed document is always present, and it may be empty.** "Nothing found" is an answer, and a script can loop over the list without asking first whether it exists. A stored record leaves an empty list out, because one fact needs one form.

**`line` is absent when a finding or a reading error concerns a whole file or a folder.**

The cost. These are two rules where one would be simpler to remember. Whoever writes a reader must know whether it holds a document or a record.

Example: `azimuth lint --json` in `payouts` with a clean model prints `"findings": []`. A tracked file found under `.azimuth/` gives one finding with `file` and no `line`. The record of a run on a clean commit holds `tree.base` and no `edits`.

Example: `azimuth status --json` for one Requirement whose Check is kept.

```json
{
  "format": "status-2",
  "requirements": [
    {
      "id": "api-admits-only-the-website",
      "capability": "api/access",
      "state": "proven",
      "review": { "state": "not reviewed" },
      "approval": "not recorded",
      "scenarios": [
        {
          "id": "another-service-is-refused",
          "checks": [
            { "id": "another-service-is-refused", "state": "kept" }
          ]
        }
      ]
    }
  ],
  "skipped_records": 0,
  "process": "default"
}
```

**The documents and their fields.** `status-2` and `requirement-2` hold one `review`. `status-1` and `requirement-1` held `verification` and `realization` in its place. In `change-2` the kinds of `rigor_lowered` are `reuse`, `checks`, `review`, `reviewers` and `focus`, and `change-1` held `verification` and `realization` in place of `checks` and `review`.

| Format | Printed by | Fields |
| --- | --- | --- |
| `status-2` | `azimuth status` | `requirements`, each with `id`, `capability` or `mechanism`, `state`, `review`, `approval` and `scenarios`. Each Scenario has `id` and `checks`. Each Check has `id`, `state`, `reason` and `detail`. Then `skipped_records` and `process` |
| `requirement-2` | `azimuth requirement show` | `format`, and beside it the fields of one Requirement entry of `status-2` |
| `check-1` | `azimuth check show` | `id`, `requirement`, `scenario`, `suite`, `claim`, `reuse`, `state`, `reason`, `detail`, `parts_changed`, `files_changed`, `failing_tests`, and `result` with `where`, `commit`, `edited_paths` and `at`. Also `markers` with `file` and `line`, `tests` with `name`, `outcome` and `duration_ms`, and `owed_by` with `reason`, `files` and `units` |
| `change-2` | `azimuth change diff` | `target`, `base`, `class`, then `requirements`, `scenarios` and `checks`, each with `added`, `changed` and `removed`. Then `markers_removed`, `not_compared`, `rigor_lowered` and `suites_moved` |
| `lint-1` | `azimuth lint` | `findings`, each with `kind`, `file`, `line`, `message` and `stops_merge`. Under `--all` each finding also has `repository`, the name of its repository |
| `structure-lint-1` | `azimuth structure lint` | `findings`, each with `rule`, `file`, `line`, `message` and `stops_merge` |
| `run-1` | `azimuth run` and `azimuth check run` | `lane`, `outcome`, `suites` with `name`, `launch` and `duration_ms`, `checks` with `id`, `state`, `reason`, `detail`, `failing_tests` and `duration_ms`, and `findings` in the commit lane. Under `--all` each entry of `suites` and of `checks` also has `repository`, the name of the repository that plans it |
| `error-1` | any command, on a reading error | `errors`, each with `kind`, `file`, `line` and `message` |
| `views-1` | `azimuth view list` | `views`, each with `name`, `output`, `blocks`, `code` and `slots`. `code` holds `state`. Each slot has `id`, `state` and `review`, which is `none`, `current` or `stale` |

**Patterns add fields to four documents, and no format number goes up.** A reader must not fail on an unknown field, so a reader of the earlier documents still works.

| Format | Fields added |
| --- | --- |
| `status-2` | `patterns`, every pattern of the project, each with `name`, `folder`, `requirement`, `review` and `uses`, the Requirement ids of its uses. A Requirement entry of a use has `pattern`, the name of its pattern |
| `requirement-2` | for a use, `pattern`, `fills`, each with `term` and `value`, and `text`, the assembled Requirement as the text output prints it. Given the id of a pattern's Requirement, the fields of its entry in `patterns`, and `text` with its terms marked and no fillings |
| `check-1` | `pattern`, the name of the pattern whose claim the Check takes, absent for a Check with prose. `claim` holds the claim with the use's fillings |
| `change-2` | `patterns`, with `added`, `changed` and `removed` as lists of pattern names. `uses_reached`, the Requirement ids of the uses that a changed pattern reaches. `checks_with_own_claim`, the Checks with prose of their own under a changed claim |

The cost. `requirement-2` holds `text`, the only prose in any document. An agent needs the assembled Requirement, and building it from `fills` would repeat the core's assembly in every skill.

**Views add `views` to `status-2`, and no format number goes up.** It counts the generated parts by state and the slots by state, and leaves out the views and slots that are current. Example: `"views": { "code": { "stale": 1 }, "slots": { "pending": 2 } }`. A project that declares views in `azimuth/views.toml`, or has a README with a digest line, always has `views`, and it is `{}` when nothing needs action. Another project has no `views`.

**In `run-1`, `suites` has one entry per launch, so a suite's name can occur more than once.** Each entry gains `condition`, `checks`, the ids requested for that launch, and `components`, the collected reads. Its `launch` and `duration_ms` describe that launch. The top-level `checks` still holds each Check's state once. Text shows the suite, condition, duration and requested Checks for each launch, including a launch that failed before the next one ran. The start and end lines name the condition too. These are added fields, and the format keeps its number.

Example: one suite has two launches:

```text
website-tests  payouts.instant=false  2100 ms  payout-waits-for-review
website-tests  payouts.instant=true   2300 ms  payout-is-sent-at-once
```

Their `suites` entries have the same `name` and different `condition`, `duration_ms` and `checks`. A crash of the first does not remove the second from the plan.

Names are lowercase with underscores. Ids and states are this document's own words: `kept`, `owed`, `passed`, `failed`, `proven`.

**A known fail is `owed` with the reason `failed on these inputs`.** Only a Check that ran in this very command is `passed` or `failed`. So `azimuth status`, which runs nothing, never prints those two.

**The values of the fields are fixed words.**

| Field | Value |
| --- | --- |
| `reason` of a Check | exactly one of the reasons for owed, as written in this document. Anything more is in the text field `detail` |
| `owed_by` in `check-1` | one entry for each reason of the table in Why a Check is owed, with `reason`, `files` and `units`. An entry whose reason is `fallback` also holds `would_owe_if_managed`, `true` when the Check would still be owed if the units were in managed folders |
| `owed_by` in `status-2` and `requirement-2` | on each owed Check, the same entries as in `check-1` |
| A Check whose launch gave no result | in `run-1` the state is `owed`, the reason is `context not applied` for that case and `no result` for other launch faults, and `detail` names the cause |
| `contradicted` | a reason. The state is `owed` |
| A Check with `Reuse: never` on a developer's machine | the state is `owed` and the reason is `runs in CI` |
| `parts_changed`, `files_changed` | a list of part names, and a list of paths from the repository root. When git no longer has the tree, the second is empty and `detail` says `files changed` |
| `requirements` in `status-2` | every Requirement, also the proven ones. The text output lists only the incomplete ones, and its quiet line counts the ones not assessed apart |
| `state` of a Requirement in `status-2` | `proven`, `incomplete` or `not assessed`, see Not assessed |
| `capability`, `mechanism` | the folder path under `azimuth/capabilities` for a Requirement of a capability, or under `azimuth/mechanisms` for a Requirement of a mechanism. An entry holds exactly one of the two |
| `review` | `state` is `not reviewed`, `current` or `owed`, with `reason` when owed. `independence` stands only in a review that has a record, and it is `not checked` until work records exist. A review has its own reasons, see below. `detail` says more, such as the part that changed |
| `approval`, `process` | `approval` is `not recorded`. `process` is `default` or `differs` |
| `outcome`, `launch` in `run-1` | `outcome` is `success` or `failure`. `launch` is `ok`, `build failed`, `crashed` or `not started` |
| `findings` in `run-1` | present only in the commit lane |
| `suites` in `run-1` | only the suites whose adapter the core started or tried to start. A suite with a missing facility or with nothing to run is not listed, and its Checks say why. When an input changed during the launch, `launch` is `ok` and the Checks say `no result` |
| `duration_ms` of a Check in `run-1` | the sum of the durations of its tests in this run. Absent when the Check did not run |
| `duration_ms` of a suite in `run-1` | the wall time of the launch in this run, with the build. Absent when the adapter did not start. It is printed and not stored |
| `result.commit`, `reuse` in `check-1` | the full commit id, of which text shows 7 characters. `reuse` is absent, or holds `value` and `reason` |
| `change-2` | `class` is one letter. Lists hold ids, a Scenario as `requirement/scenario`. `markers_removed` is a number. `rigor_lowered` is a list whose entries hold `kind` and either `check` or `requirement`. `suites_moved` is a list whose entries hold `check`, `from` and `to`. With nothing to show, the text is one line and the document says class `A` with empty lists |
| `error-1` | `file` is a path from the repository root, `line` counts from 1, and for the project file it is the line of the key |
| `file` of a finding in `lint-1` | a path from the root of the repository that its `repository` names. Without `--all` it is a path from the root of this repository |
| `uses` in `status-2` | a list of Requirement ids, empty for a pattern that no capability uses |

**An owed review has one reason,** the first in this table that applies.

| `reason` of a review | When |
| --- | --- |
| `this version records no reviews` | always, in increments 1 to 3 |
| `never recorded` | no round is recorded |
| `builder failed` | the graph builder of an area that the review watches failed. `detail` names the area |
| `not read here` | a repository that holds an area that the review watches is not read here. `detail` names the repository |
| `stale, Checks failing` | a watched file or section changed, and a Check of the Requirement has failed on these inputs |
| `stale` | a watched file or section changed, and no Check of the Requirement has failed on these inputs |
| `reopened` | a person reopened the review, and no reviewer has recorded a round since. `detail` holds the text of `--reason` |
| `round limit reached, a person decides` | a reviewer has recorded the round limit, three by default, and the last round left an open finding. `azimuth review reopen` starts a new count |
| `open findings` | the last round of a reviewer left an open finding |
| `waits for more reviewers` | the review asks for `<n> reviewers`, and fewer than n have recorded a round |

Example: `payout-is-approved-only-by-finance` has `Review: required, 2 reviewers`, and one reviewer has recorded a round with no findings. Its entry holds `"review": { "state": "owed", "reason": "waits for more reviewers", "detail": "1 of 2 reviewers" }`.

A launch with no result stores nothing, so a later `azimuth status` shows such a Check with the reason it had before the run.

The cost. These words are fixed. Rewording one changes its meaning for a reader, so it needs a new format number.

Example: a suite that does not build. `azimuth run --json` reports each of its Checks as `{ "id": "another-service-is-refused", "state": "owed", "reason": "no result", "detail": "the suite did not build" }`.

**Adding a field does not change the number of a format.** A reader ignores a field it does not know. Only renaming, removing or changing the meaning of a field does.

The cost. That rule puts a duty on every reader: a skill that fails on an unknown field breaks at the next release. The skills that ship with the CLI are written that way from the start.

Example: `azimuth run --json` after an agent broke one of two Checks. The ids of the second Check and of the tests are invented.

```json
{ "format": "run-1", "lane": "local", "outcome": "failure",
  "suites": [ { "name": "api-tests", "launch": "ok" } ],
  "checks": [
    { "id": "another-service-is-refused", "state": "passed", "duration_ms": 412 },
    { "id": "anonymous-request-is-refused", "state": "failed",
      "failing_tests": ["CallerAccessTests.Refuses_anonymous_request"],
      "duration_ms": 388 }
  ] }
```

A second run on the same content prints both Checks without running them: the first as `kept`, the second as `owed` with the reason `failed on these inputs`, and the outcome is a failure again.

**A command ends with one of three statuses.**

| Status | Meaning | Examples |
| --- | --- | --- |
| 0 | the command did its job, and what it judged is fine | a lane that ends with success, lint with no finding, any reading command that could answer |
| 1 | the command did its job, and the tree is not fine | a failed Check, an owed Check in the commit lane, a lint finding that stops the merge |
| 2 | the command could not do its job | a reading error, a wrong argument, `azimuth run` under a CLI version other than the pinned one, a missing common ancestor, a missing entry for the model repository in `.azimuth/checkouts.toml` |

Only `azimuth lint`, `azimuth structure lint`, `azimuth run` and `azimuth view check` judge the tree. The reading commands end with 0 whenever they could answer, also when the answer is "failed". The two failures ask for different actions: after 1 an agent fixes the code, the tests or, for a lint finding, the model, and after 2 it fixes the model, the command line or the installation. CI needs no knowledge of this, because any value other than 0 fails the job.

A wrong argument is anything the CLI does not know: a command, a flag, a lane, or the id of a Check or a Requirement. `azimuth run --lane commit --all` is a wrong argument too, because the commit lane judges one repository.

The cost. A script that only looks at the status cannot tell a failed Check from an owed one in the commit lane. It has to read the document.

**`azimuth change diff` is what a person reads before a merge on the core rung**, where the merge stands for the approval. A removed Check and a loosened `Reuse:` appear there.

Example: on the branch of the first change in `payouts`, `azimuth change diff` prints one Requirement added with its Scenarios, two Checks added, class D because Requirements changed, and nothing removed. After `azimuth run`, `azimuth status` prints one line, because the only Requirement in the model is proven.

**The base of `azimuth change diff` is the target as the remote has it.** The CLI takes the target branch from the first remote that has it, `origin` first, and compares the working tree with the common ancestor. A target that the clone does not have ends with status 2.

**Each list of `change-2` names the thing whose own text changed.**

| Thing | It is changed when |
| --- | --- |
| A Requirement | its text above its first Scenario, its capability, or its evidence declarations changed: what `Checks:`, `Review:` and `Focus:` require of it, from every level. An edited Scenario does not put its Requirement on the list |
| A Scenario | its text changed |
| A Check | its claim, its Requirement, its Scenario, its `Suite:` line or its `Reuse:` line changed |

Blank lines at either end of a text do not count.

#### The `change page` command

`azimuth change page` renders one static HTML page of the change in progress from the working tree, with no web server. The page follows one reading order: the proposal, then each Requirement the change adds or changes, with its Scenarios, its entry in `realization.md` and its Checks; each changed pattern appears once, and the full text of each Requirement is folded under it. Content that is not committed yet is marked as such. The command prints the path of the page. With `--open`, it also opens the page in the default browser: `open` on macOS, `xdg-open` on Linux, `start` on Windows. Where no browser can be opened, such as over SSH, the command still prints the path and says that it could not open it, with exit status 0.

**The page is written to `.azimuth/pages/change.html` in the worktree, again on every run.** `.azimuth/` is ignored by git, so the page never enters a commit.

**The proposal is the one in the change folder that the branch adds under `azimuth/changes/`, compared with its target.** The base is the one `azimuth change diff` uses. With no such folder, the page says "no proposal" and shows the rest, as for a fix under a grant. With several, the command stops with exit status 2 and names them, and `--change <name>` chooses one. In a code repository, the folder is read from the model checkout that `.azimuth/checkouts.toml` names. Example: the branch of `bulk-import` adds `azimuth/changes/bulk-import/`, and the page opens with its proposal.

**Under the proposal, the page names the initiative whose map lists the change, and shows that row.** The page computes both from the maps on the working tree, in `azimuth/initiatives/` and in `azimuth/initiatives/finished/`. The maps are read from the same checkout as the proposal. The proposal names no initiative, so the link still goes one way. Example: the map of `partner-platform` has the row `partner-api-keys`. The page of `partner-api-keys` names `partner-platform` under the proposal, and shows that row with its "Takes from" and "After". The page names an open initiative by its bare name. It names a finished one by its folder as it stands under `azimuth/initiatives/`, such as `finished/2026-12-18-partner-onboarding`. Example: a change that the map of the finished `partner-onboarding` lists shows `finished/2026-12-18-partner-onboarding` under its proposal.

**With no map that lists the change, the page says "no initiative's map lists this change".** Example: a change that renames the partner routes starts with no initiative, so its page says that. At the hand over the change creates `partner-routes` with itself as the first row, and the next page names `partner-routes`. When the maps of two initiatives list the change, the page names both, each with its row. Example: suppose the maps of `instant-payouts` and `partner-platform` both list `payout-currency`. The page of `payout-currency` then names both initiatives, each with its row. When both initiatives are open, lint reports such a change. A row `initiative <name>` lists no change. With no proposal, the page names no initiative, because it has no change name to look for.

The page that the server shows is another one, see The change page.

Example: an agent changes a Scenario of `payout-is-approved-only-by-finance` and has not committed it. The person runs `azimuth change page --open` and reads the Requirement, marked as not committed, before the merge.

### Signing in

- **One server per project.** Its address is in the repository's configuration. The credential is in the home directory.
- **A person signs in with `azimuth login`. Agents and CI take a token from the environment.** They have no login command.
- **First version of the CLI sign-in:** a pasted token or an environment variable.
- **Later for the CLI:** a browser flow through the server's own page, with any OIDC provider. The pages themselves need a browser sign-in from the first version, because a person's decisions happen there.
- **Least role.** Publisher and owner tokens are never stored on a developer's machine.
- **The server authenticates its own users.** There is no single sign-on across servers.
- **No contact until configured.** The CLI contacts nothing and sends no telemetry until a server is configured. The hosted server is the default only for an explicit `azimuth login` in a project that names no server.

### What the server computes

- Lookups by fingerprint, including the answer "contradicted".
- Stability per Check, and misses per provider and structure profile.
- Scores for methods that run in a trial mode.
- Requirement Status per deployment, described in the next part.
- The page per Requirement: evidence, Challenge states, review states.

The modules, pages and gates of the server are described in the part "The server".

## Release, deployment and status

A release is a declared record of content. A deployment is an observed fact. Requirement Status is computed for a deployment.

### Release and deployment

|  | Release | Deployment |
| --- | --- | --- |
| What it is | A declared, immutable record | An observed fact |
| Who makes it | Trusted CI, from a request in git | The Azimuth Collector, which only reads |
| Contents | One commit per repository, the builds, the image digests, the model revision it ships | Which release is applied, the image digest of every ready instance, the rollout identity |
| Identity | The release fingerprint | A new one per rollout. A rollback is a new deployment |
| Gate | None of its own | None. Status is computed for it |

### Two questions, two places

|  | Question | Compared | Answered by | Words |
| --- | --- | --- | --- | --- |
| Planning | Is this result still true for this code? | The fingerprint | The core, on any machine | Kept, owed |
| Status | Does this result say anything about this deployment? | Provenance and configuration values | The server only | Applies, does not apply |

**Planning never needs to know what production is configured with.**

### When a result applies to a deployment

**Provenance.** The running image was built from the content the Check ran on. The release's commits give the tree, and a reference result with an equal fingerprint applies.

**A result depends only on the keys its Scenario's effective condition states.** In a deployment every declared key is set explicitly. For each stated key every listed component, and every ready instance of each, must report the same typed value, and that value must equal the condition. Other keys do not decide whether the result applies. Provenance and the fingerprint still apply; equal values never make a result apply to code it did not run on.

**A `Context:` condition that is false makes its Requirement or Scenario "Not applicable here".** No evidence is needed for that case. A Scenario with no condition of its own keeps its Requirement's condition. A mismatch is not owed: running the same tests again cannot change the deployment's value. The fix is a Scenario for that value, a change of the stated value, or a change to the deployment. A flag switch makes the Scenarios for the new value begin to apply and the others become not applicable. Nothing runs again just for the switch. There are no deployment-named variants.

**The Azimuth Collector is not a service that stays up, and it is not the OpenTelemetry Collector.** It is a one-shot run for one environment, started after each deployment and on a schedule, that only reads and stays out of launches. It reads reports and sends an observation to the server. It runs where the instances can be reached. The server never calls into the environment, and Azimuth has no discovery interface. Kubernetes comes first. The Collector for Kubernetes finds workloads by the deployment configuration's mark `azimuth.sh/component`, whose value names the component. That configuration belongs to whichever area holds it; no area is special. A team with another environment writes a collector of its own against the observation.

**An observation names the deployment and every ready instance.** For each it gives the component named by its mark, the environment's instance identity, its image digest, the time read, and its report or the cause it could not be read. The Collector tries every ready instance at its own address, never an address that spreads requests, and uses the component's declared report path. It proves that the set of ready instances stayed the same across its reads. An observation is not sent if that set changed. A ready instance tried but unreadable stays in the observation.

**Disagreeing values withhold every result that depends on that key.** The server shows a deployment finding naming the key, components, instances, values and when it was first seen. An absent declared key or value is a finding and a result stating it does not apply. A deployment report that shows any value applied by Azimuth is a finding and lets no result apply to that deployment.

**An unreadable ready instance withholds results that depend on its component's keys.** No answer in time, no report or a report outside its format stays in the observation with its cause. The server shows the instance, component and cause. A later observation that reads it can restore those results. The Collector still tries every other ready instance.

**A report whose component name differs from its mark withholds results for both components.** The observation keeps both names and the server shows the finding, including an undeclared reported name. No result depending on a key listed for either component applies until a later observation finds every name agreeing with its mark. Other components' keys are unaffected. The report's name guards a wrong mark or address; instance identity still comes only from the environment.

The cost. One slow ready instance can withhold every result depending on its component's keys. A wrong name can withhold those of two components. A rolling deployment can report disagreement for minutes. Each new environment needs a whole collector, and unreachable instances cannot be observed this way.

Example: Kubernetes has three ready Pods marked `api`. The Collector reads `/internal/azimuth` at each Pod's address, lists them again, and finds the same set. Two report `payouts.instant=true`, and the third does not answer. The observation includes that cause, so results depending on this key do not apply. Later all three answer `true`, and `website` reports `true` too. The Scenario `payout-is-sent-at-once` begins to apply if its provenance and fingerprint also match; a Scenario for `false` is not applicable.

**Open for deployment observations.** No rule is chosen yet for these cases:

| Question | What remains open |
| --- | --- |
| No ready instance of a listed component | Is the component unavailable, is its value unknown, or can any result apply? |
| A value cannot be read by its declared type | Which finding is shown, and which results are withheld? |
| The set of ready instances changes across reads | The observation is not sent. When is another read tried, and how is the old observation shown meanwhile? |
| A component reports a key it is not listed for | It is a finding. Which results, if any, are withheld? |

**One limit.** A value nobody declared is invisible, like an input nobody named. A value that differs between concurrent requests belongs in a Scenario's setup, and an observation cannot say where that given occurs.

### Checks on a running system

Such a Check takes a deployment as its subject, and its results always expire.

|  | Check on the tree | Check on a running system |
| --- | --- | --- |
| Examines | What the run builds from the tree | A deployment that exists on its own |
| Subject part of the fingerprint | The input list | The deployment's identity |
| `Reuse:` | By content | `for N days` or `never`. By content is refused |
| Owed when | Content changed | New deployment, time expired, or the test code changed |
| Lanes | Local and commit | Rollout and scheduled |
| Which deployment it measured | Does not apply | The server works it out |

**Reuse by content is refused** because a running system changes without a commit and without a rollout.

**The test does not name the deployment.** It reports what it measured and when. The server attributes the measurement to a deployment only if observations of the Collector before and after it show the same deployment.

**A control or a facility is mandatory.** For many such Checks "no answer" is the pass, and a broken test also gets no answer.

Example: a Check tries the API's address from outside the cluster, with `Reuse: for 1 day`.

| What happens | Effect |
| --- | --- |
| A rollout completes | New deployment, so the Check is owed. The rollout lane runs it |
| A day passes with no commits | Expired. The scheduled lane runs it |
| Someone changes a firewall rule by hand | Noticed within a day at most |
| A rollback | A new deployment, so owed again |

Open: what follows a fail on a running system, such as alerting or rollback. Not designed: tests that write data into production.

### Image scanning

Scanning the running images for known vulnerabilities fits the model as a Check on a running system.

| How "nothing found" can be false | Answer | Kind |
| --- | --- | --- |
| The scanner or its database is broken or empty | Scan a pinned old image with a known vulnerability. That id must be reported | Facility of the suite |
| The scanner did not understand this image | Its report must name a recognized operating system and a package count above zero | Control of this Check |
| The database is old | The database version is a named input. A new version makes the Check owed | Input |
| It scanned a different image from the one that runs | The test reports the digest it scanned. The server matches it with the running digests | Attribution |

### Across repositories

**A project tree is one tree per repository of the project.** A change compares two project trees. A release is a project tree that was built. The status of a Requirement is computed on a project tree, because its roots and its Checks may sit in areas of different repositories. Wherever this document says "tree" for a change, a status, a class of change or a baseline, it means the project tree.

**A Check lives in one repository and takes its inputs from the project tree.** Its tests are in that repository, and that repository plans and runs it. The claim comes from the model. Source inputs may come from any area of any repository. A project with one service per repository needs this: a contract test in one service that starts another depends on the other's code.

**A merge does not wait for Checks in other repositories that it made owed. Only the deployment gate waits for them.** A commit in one repository can make a Check in another owed. That is computed on any project tree, and status shows it. Repositories therefore meet in two places: at a change that spans them, and at a release.

Example, supposed: the repository `payouts-cli` holds a command line tool of the payouts product, written in Rust. Suppose it has tests that start the components `api` and `worker`, both built from `payouts`. A commit in `Payouts/` in `payouts` makes those Checks in `payouts-cli` owed, though nothing in `payouts-cli` changed. The pull request in `payouts` merges without them. A deployment of the new `api` waits for them.

**Across a repository boundary an input has one of three grains.**

| Grain | How the Check learns what it used of the other repository | What can go wrong |
| --- | --- | --- |
| Whole component: the content of all areas it is made from | nobody names anything | nothing. It is only expensive |
| Structure units, for example endpoints | the run records which units of the other component served the test | a dependency that is not a request, such as a background job |
| A contract | the test runs against a stub made from a contract file, and the other repository has its own Check that it honors the contract | nothing crosses the boundary. It is a way of testing, not a feature of Azimuth |

**The component is the first grain.** It needs nothing. An artifact from outside the project, such as a database image, stays a plain pinned digest, because nobody in the project can say what it was built from.

**Later: unit digests.** Each repository publishes one digest per structure unit. It is the hash of the files that unit resolves to, computed by that repository's own structure profile and providers. A Check elsewhere takes those digests as inputs, so it never needs the other repository's toolchain or its files. The list of units comes from the result's own run, as for coverage.

**A hand-written list may never narrow an input.** A wrong narrow is silent, because it only keeps a result that should be owed. Only a recorded or computed list may narrow.

**An area is a hand-written list, so an area never narrows an input by itself.** Without an input provider, every file of the repository is an input of every Check. Only a provider narrows, because it computes its list from the build. While the fingerprint is coarse, the inputs of a Check are its claim and every file of the repository its suite lives in. A file of another repository is not an input until a build record names it.

Example: in `payouts` the area `api` mounts the API project and its test project. The API project references `ServiceDefaults`, which sits at the repository root, and `global.json` at the root chooses the SDK. A fingerprint cut to the area would keep a result after an edit to either one, and nothing would show it. The MSBuild provider finds the reference by itself.

**The cost of the finer grain.** The other component must be able to say what it served, through its logs or traces. The saving is unmeasured: a file that everything references still makes everything owed.

Example, supposed: tests in `payouts-cli` call the import routes of a started `api`, which the slice `Payouts/ImportPayouts` offers. A commit in `Approvals/` of `payouts` changes the component `api`. At component grain every such Check is owed. At unit grain none is, because no digest of `Payouts/ImportPayouts` changed.

**A build record links a built artifact to the content it was built from.** An artifact is any built thing: an image, a package, a binary.

| Rule | Why |
| --- | --- |
| A build record says: this artifact digest was built from this content of these areas. It names areas, not a component, because an artifact need not be something that runs | it is the only link between an image and source |
| Trusted CI writes it when it builds, under its credential | an image label alone is written by whoever pushed the image |
| A test reports the digest of every artifact it started or read. The server turns it into the content of the areas it was built from | the test needs to know nothing about the other repository |
| With no build record the input is unnamed, and only `Reuse:` can keep the result | a test that starts "latest" must not look proven |
| A release is a set of build records plus the model revision | the builds of a release and the builds a test starts are one thing |
| On the core rung a developer builds the other component from a local checkout | then the content is known without a server |

**A test never has to chase the newest commit of another repository.** It runs against a build that exists, and its result is valid for exactly that content. Whether anybody needs that content is decided at the deployment gate.

**The cost.** Checks across repositories can run only against builds that exist. A team that wants them on every merge must build an image on every merge.

Example: `payouts` builds images only in its release workflow. So a Check in `payouts-cli` that starts the API could run only against release candidates. The release workflow builds the API image and writes a build record for `api`. The CI of `payouts-cli` pulls that image by digest and runs the Check. The deployment gate then finds a reference result for the candidate content.

Example of an artifact that is not an image: an export template package of `payouts` is built by `templates/package.py` from `templates/exports` in the area `export-templates`, and it is not tracked in git. The test `tests/templates.rs` in `payouts-cli` reads such packages. With a build record per package and the digests reported by the test, a commit in `templates/exports` makes that Check owed, because no result exists for a package built from the new content.

**What qualifies a path depends on what the path is for.**

| Kind | Qualified by | Why |
| --- | --- | --- |
| A declaration in the model: a root, the scope of a grant, the paths that define a runner class | area, with a path inside one of its mounts | the model speaks in areas. The declaration survives a moved folder and a repository split, because only the topology changes |
| A record: a work record, authorship, a commit record | repository and path | a record says what happened to a commit of one repository. It stays true after the topology changes |

**The server shows records by area by reading the topology of the tree that the record is about.** Nobody stores the area in a record.

**A declaration may only name an area.** Every file belongs to exactly one area, so a declaration can reach any file through its area.

**A grant covers only what its scope names, and a scope can only name areas.** No file is outside every area, so a new folder cannot arrive under a grant unnoticed: lint reports it until a change places it in an area, and a person sees that change.

**The cost.** More areas to declare, and every folder needs a home.

Example: a grant for agent-written fixes is scoped to area `worker`, mount `source`, which today is `src/Worker` in `payouts`. If `worker` later moves into a repository of its own, the grant holds with no edit, and only the topology changes. The work records of the old fixes still say `payouts` and the old paths, which is what happened. A change that also edits `.github/workflows/` is not covered by that grant, because that folder belongs to another area.

**Correctness does not depend on one repository telling another.** A dispatch between CI systems only makes a new result arrive sooner.

**How one repository sees the rest of the project tree.**

| Rule | Why |
| --- | --- |
| Every repository holds `azimuth/repository.toml`: the name of the model repository and its own name | the topology is declared in the project file of the model repository, and the mounts of its areas in the repository's own file |
| On a developer's machine the rest of the project tree comes from local checkouts | it works on the core rung and with no network |
| The paths to those checkouts are in `.azimuth/checkouts.toml`, local and never in the tree | they differ on every machine |
| The CLI reads the files of each other checkout as they are in its folder, committed or not | a change in two worktrees is read as it stands |
| For an open change every repository uses the same branch name | the CI job of a code repository then checks out the model on that branch where it exists, and on the target branch elsewhere |
| Lint, run and status print one line for each repository read | a wrong checkout is visible at once |
| The CLI reads the local stores of all those clones | a change in two clones has its records in two stores |
| Status reads the results of another repository from that repository's local store when an entry of `.azimuth/checkouts.toml` names its checkout | the store is the one place where a repository's results live. A result of `azimuth run --all` is not copied |
| In CI the model comes from a checkout of the model repository, and the content of another component comes from its build record | no other channel between repositories is needed |
| The model repository merges first | the other order leaves markers that name unknown Checks, and lint in the code repository fails for everyone |

**Two costs.** Between the two merges the model says something that the code repository's target branch does not have yet, and status shows it as unproven. And the CI of a public code repository needs read access to a private model repository.

Later: the server supplies the model to a code repository's CI, so a public repository needs no access to a private one.

**A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml`.** The file is untracked. It maps a repository name to the folder of a local checkout of it, and a relative path is counted from the worktree's root. Only a person or an agent writes it. The CLI never guesses a folder.

| Question | Rule |
| --- | --- |
| The entry of the model repository | required. Without it every command except `azimuth init` and `--version` stops and prints the line to add, `payouts = "<the folder of a checkout of payouts>"`, and ends with status 2 |
| The entry of another repository | optional. Without it the Checks of that repository's suites are listed as living there and not read here, and status says so, and status prints "not read here" beside each such Check. `azimuth run --all` and `azimuth lint --all` skip such a repository and print it as "not read here" |
| An entry whose folder's `repository.toml` names another repository, or another model repository | an error that names both |
| An entry whose folder does not exist | an error that names the entry and its folder, and ends with status 2 |
| A checkout that is read as the model | its `repository.toml` must name the same `model_repository`, and its project file must list this repository. Otherwise lint names both and stops |

**Lint, run and status print one line for each repository read:** its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them: paths that are edited, new or deleted, as a run counts its edits, and none that git ignores. When this repository is on a branch that the other checkout's clone also has, and that checkout is on another branch, the line says so. It is not a finding. With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. The line for each repository read goes to standard error, so standard output holds only the result: the lines the command printed before, or with `--json` exactly one document.

**Under `--all` the text output puts the repository's name before each suite, Check and finding of another repository,** as in "payouts-cli: tools/ is in no area".

Example: `azimuth run --all --json` in `payouts` prints the Cargo suite with `"repository": "payouts-cli"`, and each of its Checks with the same key. `azimuth lint --all --json` prints the `tools/` finding with `"repository": "payouts-cli"` and `"file": "tools"`.

**Under `--all` the command reads one model, and goes one step.** The model is this repository's own, or the model checkout that this repository's `.azimuth/checkouts.toml` names. The markers of every repository it reads are checked against that model, and every suite runs under its pin. `--all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names, and not the `.azimuth/checkouts.toml` of another repository.

**Status and `azimuth run --all` compute a Check of another repository as that repository would, with its graph builders.** Each builder starts in that checkout, with the cache of that worktree. Example: status in `payouts` shows the Cargo suite of `payouts-cli`, and starts the Rust graph builder of the area `cli` in `../payouts-cli`.

Example: `payouts-cli` names `payouts = "../payouts"` and `payouts-deploy = "../payouts-deploy"`. `payouts-deploy` names a different model checkout, `payouts = "../../main/payouts"`. `azimuth lint --all` in `payouts-cli` checks the markers of all three against `../payouts`, and never reads `../../main/payouts`.

Example: in `payouts-cli` on the branch `instant-payouts`, lint prints "payouts: ../payouts, branch main, while a branch instant-payouts exists there". The marker of a new Check then names a Check that this model does not have, and the line explains why.

Example: a change across both repositories is a folder that holds a worktree of each, on the change's branch. The worktree of `payouts-cli` holds `payouts = "../payouts"` in `.azimuth/checkouts.toml`, and the next change's folder of the same shape takes the same line.

**The CI job of a code repository checks out the model repository beside its own checkout, before it installs Azimuth.** It takes the branch of the same name when the model repository has one, and the model repository's target otherwise. The job writes the model repository's line into `.azimuth/checkouts.toml`, then runs the install line and `azimuth run --lane commit`, as the job of the model repository does. Where the CI cannot read the model repository by default, it gets a read-only credential of the host, kept as a secret of the code repository. Azimuth reads no credential. Azimuth ships no action or job for this.

The steps for GitHub Actions, in the job of `payouts-cli`. Both checkouts stand inside the workspace: the code repository in `payouts-cli` and the model in `payouts`, so `../payouts` is true from the code repository's root. The secret `MODEL_READ_TOKEN` is a read-only token of the host, kept as a secret of the code repository. It is needed only when the job's own token cannot read the model repository. On a push there is no `GITHUB_HEAD_REF`, and the job takes the target without a lookup.

```yaml
steps:
  - uses: actions/checkout@<commit id>
    with:
      path: payouts-cli
  - name: Choose the branch of the model
    id: model
    env:
      MODEL_READ_TOKEN: ${{ secrets.MODEL_READ_TOKEN }}
    run: |
      ref=main
      if [ -n "$GITHUB_HEAD_REF" ] && git ls-remote --exit-code --heads \
        "https://x-access-token:${MODEL_READ_TOKEN}@github.com/payouts-org/payouts" \
        "$GITHUB_HEAD_REF" >/dev/null 2>&1; then
        ref="$GITHUB_HEAD_REF"
      fi
      echo "ref=$ref" >> "$GITHUB_OUTPUT"
  - uses: actions/checkout@<commit id>
    with:
      repository: payouts-org/payouts
      ref: ${{ steps.model.outputs.ref }}
      path: payouts
      token: ${{ secrets.MODEL_READ_TOKEN }}
  - run: |
      mkdir -p .azimuth
      echo 'payouts = "../payouts"' > .azimuth/checkouts.toml
    working-directory: payouts-cli
  - run: curl -fsSL https://azimuth.sh/install | sh
    working-directory: payouts-cli
  - run: azimuth run --lane commit
    working-directory: payouts-cli
```

Example: a pull request of `payouts-cli` from the branch `instant-payouts` checks out `payouts` on `instant-payouts`. After `payouts` merges that branch and deletes it, a new run of the job checks out `main` of `payouts`.

Example: for the change `bulk-import`, both `payouts` and `payouts-cli` have a branch `bulk-import`. Lint in `payouts-cli` reads the model from the local `payouts` checkout and prints "payouts: ../payouts, branch bulk-import". If that checkout is on `main`, the line says "branch main, while a branch bulk-import exists there", and a marker for an unknown Check is explained.

**A change that spans repositories has one verdict.**

| Rule | Why |
| --- | --- |
| The verdict is computed on the change's project tree: the change branch where it exists, the target branch elsewhere | approvals, reviews and the acceptance belong to the change, not to a pull request |
| Every pull request of the change shows that same verdict | nobody merges one half because that half looked green |
| The verdict waits for every owed Check that lives in a repository where the change has a branch | those Checks are the change's own. Checks in other repositories wait for the deployment gate |
| A Check that needs an artifact built from the change branch counts when CI builds that artifact. Otherwise the usual rule applies: a local result that a person accepts, never a grant | no new rule is needed |
| The change ends when its last branch is merged | the change page is frozen and the folder moves to `changes/finished/` only then |
| A change that wants to merge in parts is several changes in a map | a verdict has no halves |

**Two costs.** No merge across repositories exists. After the first merge the second pull request can turn red because its target branch moved. Then the target branches hold a model that the code does not meet, status shows it as unproven, and the deployment gate holds. And the slowest CI decides: the pull request in the model repository waits for the CI of every repository of the change.

Example: the change `bulk-import` edits the model and `Payouts/ImportPayouts.cs` in `payouts` and `src/` in `payouts-cli`. Both pull requests come from a branch `bulk-import` and show one verdict. It waits for the approval of the Scenarios, for reviews that are current for both contents, for the API tests from the CI of `payouts`, and for the Checks behind `tests/payouts.rs` in `payouts-cli`. Suppose `payouts-cli` has no CI yet, so no reference environment can run its Checks. Until one is listed, every one of them needs a person's acceptance of a local result.

## Structure and packages

Precision in change tracking comes from knowing how the code is organized. A structure profile supplies that knowledge, and it is optional.

### Structure profile

**A structure profile defines structure kinds, maps each to a fixed role, and states structure rules.** An enforcer checks each structure rule. A rule declared `level = "review"` has no enforcer, see Guidance on rules.

**Units come only from kinds.** A kind has `name`, `role`, `match` and `unit_name`. A match is by path or by code. Example of a match by path: `{Domain}/{Name}.cs`. Example of a match by code: every class that implements `IPayoutRule`.

```toml
[[kind]]
name = "slice"
role = "operation"
match = { path = "{Domain}/{Name}.cs" }
unit_name = "{Domain}/{Name}"
```

With this kind the file `Payouts/ApprovePayout.cs` is the unit `slice Payouts/ApprovePayout`.

**The first kind that matches decides, in declared order.** A team structure profile's kinds come before the stack's. Example: `Payouts/PayoutsSetup.cs` matches both `setup` and `slice` in the table below, and `setup` stands first.

Example: the kinds of the vertical-slice structure profile for the payouts `api`, in declared order.

| Kind | Which code is one | Role |
| --- | --- | --- |
| start-up | `Program.cs` | global |
| setup | `{Domain}/{Domain}Setup.cs` | setup |
| policy | `{Domain}/{Name}Policy.cs` | private |
| common | a file under `Common/` | shared |
| entity | a file under `Domain/` | shared |
| ef-configuration | a file under `Database/Configurations/` | shared |
| slice | `{Domain}/{Name}.cs` | operation |
| slice-test | a test class under `tests/Api.Tests` | test |
| harness | a file under `Harnesses/` | apparatus |

**A unit may be one file, a part of a file, several files or no single file.** Examples: one class in a file that holds several is a part of a file, a partial class in two files is several files, and a rendered Kubernetes object comes from no single file. A unit from no single file has a digest of its own. Other digests stay at file grain.

**Units of one structure profile do not nest.** The first kind that matches decides, so a piece of code belongs to one unit. Where a structure profile finds several units in one file, the units share the digest of the file, and an edit to the file counts as an edit to each of them. A file that holds units of a code role and units of the role test or apparatus is a finding of structure lint.

Example: `Payouts/ApprovePayout.cs` holds the endpoint, the request and the handler of one operation. They are parts of the unit `slice Payouts/ApprovePayout` and have no kind of their own.

**A kind may declare `side`.** The sides that a structure profile publishes are the values that its kinds declare, and no other list names them. A link end takes the side of the unit it comes from. A need in a library area takes it too, see Links. Example: the Next.js profile of the payouts `website` has a kind `client-component`, which matches the files that start with `"use client"` and declares `side = "browser"`. A `fetch` in such a file is a need of `website (browser)`. This rule keeps browser code from calling `api` directly:

```toml
forbidden = { fact = "link", where = [{ from_side = "browser", to_component = "api" }] }
```

**A kind describes the convention strictly.** A structure rule reports code that does not follow it. Example: the route that approves a payout is mapped in `Program.cs`. The kind `slice` does not widen to fit it, and a rule reports the route.

**"A file holds one unit" is a structure profile rule and not a core rule.** Example: the payouts profile states it, so a second top-level class in `ApprovePayout.cs` is reported. A project with another profile may keep several units in one file.

### The core rule

**Only tests, apparatus and global units reference an operation.** Any other reference is a finding of structure lint. The rule needs a graph builder. Without one, it does not run. It protects the meaning of the role.

Example: if `ApprovePayout` called a method of `RefundPayout`, structure lint would report it. Status would otherwise call an edit of `RefundPayout` a change of the Check's own code for Checks that never reach its route.

**Apparatus may reference an operation, because tests often prepare their state through the operations of the product.** Example: the builder `SeedApprovedPayout` sends the commands of `CreatePayout` and `ApprovePayout`, and structure lint reports nothing. An edit of `CreatePayout` then owes the Checks whose tests use that builder. A team that prepares state only in the database writes that as a rule of its own structure profile.

**A registering reference is not a reference for the core rule.** Example: the router `refunds` registers `refunds::refund_payout::handle`, and structure lint reports nothing. A call of the handler from the router's own code would be reported.

### Code that nothing references

A framework loads some code that no code references. Azimuth finds such code in the ways below.

**A kind may declare `discovered_through = "<interface>"`.** It names the interface through which start-up finds the units of the kind without naming them. Only a kind of the role operation or setup may declare it. The closure from global code does not follow implementations of that interface. The interface is declared and never guessed from the kinds, because a guess could cut a needed edge.

Example: `Program.cs` of `api` finds every slice through `IEndpoint`, so the kind `slice` declares `discovered_through = "IEndpoint"`. An edit of `ApprovePayout.cs` then does not owe every Check that starts `api`.

In Rust, start-up finds units without naming them through a registry of trait objects, such as `inventory` or a `linkme` distributed slice of `&dyn Endpoint`. The kind names that trait in `discovered_through`. Example: every slice of a Rust service submits a `&dyn Endpoint`, and `app` calls `Endpoint::register` on each, so the kind `slice` declares `discovered_through = "api::Endpoint"`.

**Three layers cover code that the framework loads and nothing references.**

1. **Targeted rules that a team turns on.** Example: a .NET structure profile has the rule "EF configurations are applied explicitly", so `ApplyConfigurationsFromAssembly` is a finding.
2. **Graph builders that model conventions.** A structure profile declares the file conventions of a framework as references. Example: the Next.js profile of `website` declares `layout`, `error` and `not-found`, so `layout.tsx` is referenced by the pages below its folder.
3. **Unreached code, a finding of the core.** A unit of the role operation, private or shared that no link or reference reaches and no suite loads is a finding of structure lint. A call through an interface reaches each implementation of the called member, see The code part. A reference reaches only from a unit that is reached itself, so units that reference only each other are all unreached code. Example: `Payouts/ExportJob` and `Common/ExportFormatter` reference only each other, and structure lint names both. Reach starts at tests, global units, units of the role setup, the units of the files that a suite loads, and the units that a discovery interface finds. A link reaches only from a reached unit too. For apparatus, reach starts at tests and at the units of the files that a suite loads, so two apparatus units that reference only each other are both reported. For planning it owes only the floor. Inside a managed folder the finding stops the merge, so the team declares how the code is loaded, or deletes it. Tests, global units and apparatus are never unreached code. Unreached code is found only inside managed folders. Outside them, every unit of a code role takes the global fallback, and so does apparatus that nothing reaches. Example: nothing references `Common/PayoutExport`, and no suite loads it. Structure lint names it. An edit of it owes only the floor. The merge stops until code that runs references it, the team adds a `loads` entry to the suite that runs it, or the team deletes the file. A unit of the role operation or setup may also be found through a discovery interface, with `discovered_through` on its kind.

**The global fallback makes a file or a unit an input of every Check of the suites that use its area.** Files that are not units says when a suite uses an area. It serves a file that no kind claims, and outside managed folders the units of a code role and the apparatus that nothing reaches, see Managed folders. So no Check that starts the component is left out because of it.

**A kind may count its members by use,** such as the DbSet members of a database context and navigation properties. It is a property on the kind. Counting by use changes only planning. Structure rules see every reference.

Example: `PayoutsDbContext` has a DbSet for payouts and one for payout limits, and its kind counts them by use. A slice that reads only payouts reaches the entity `Payout` and not the entity `PayoutLimit`.

**A .NET structure profile may make EF configurations shared units that are reached with their entity.** They are not global. Example: the .NET profile of the payouts `api` does this. A slice that reaches `Payout` also reaches `PayoutConfiguration`, and a Check that reaches neither does not owe an edit of it.

### Structure rules

**Structure rules have three kinds.** Each rule with a verdict should have planted cases, which are examples that break it, see The structure profile file.

| Kind of rule | What states it | Example |
| --- | --- | --- |
| A rule from roles | the core, from the roles of the units | only tests, apparatus and global units reference an operation |
| A rule over the graph | the structure profile, with the form `reference`, which has `from` and `to` | forbidden: from a slice to a harness |
| A rule over facts about calls and names | the structure profile, with the form `fact`, or an outside tool whose report is read as SARIF | every HTTP call in a test names its route at the call |

**Rules have two homes.** The core holds the rules that follow from the roles, and they are always on. A structure profile holds everything else.

**A rule states its verdict with exactly one of `forbidden`, `required` and `allowed`.** Two of them, or none, is a reading error. A rule with `level = "review"` has no verdict, see Guidance on rules.

| Key | What is a violation | Example |
| --- | --- | --- |
| `forbidden` | every match | a reference from a slice to a harness |
| `required` | every subject that the form names and that does not match | a class that implements `IEndpoint` and is not nested in a static class |
| `allowed` | anything outside the list | a reference from a slice to a unit that the list does not name |

For a `fact` rule, `required` asks every row of the fact to meet `where`. For a `reference` rule, it asks every unit that matches `from` to reference a unit that matches `to`.

**A rule of the structure profile that the core evaluates has one of two forms: `reference` and `fact`.** The core knows no language, and neither form does. A `reference` rule speaks about references between units. A `fact` rule speaks about the rows of a fact. Example: `forbidden = { reference = { from = { kind = "slice" }, to = [{ kind = "harness" }] } }` is a `reference` rule.

**Rules have no order, and they combine by "and".** A reference must satisfy every rule that speaks about it, and no rule overrides another. So a deny-all with explicit allows is one `allowed` rule over one subject. To loosen it, a team edits the list of that rule. A reference to code outside the repository, such as a framework type, is a reference to no unit and is not counted. Example: this rule of the payouts profile says what a slice may reference.

```toml
[[rule]]
id = "slices-reference-shared-private-and-entities"
says = "A slice references shared code, private code and entities."
allowed = { reference = { from = { kind = "slice" }, to = [{ role = "shared" }, { role = "private" }, { kind = "entity" }] } }
```

`ApprovePayout` references `Money`, and that is fine. A reference from `ApprovePayout` to the harness `PayoutsScene` is reported.

Example: a rule of the payouts profile about setups. A capability setup contains only readable registrations. Every implementation it registers is declared under the setup's own folder. Every service type is declared there too, or is an extension point listed in the structure profile.

```toml
extension_points = ["Payouts.Common.ISeeder"]
```

`PayoutsSetup` registers `PayoutLimitSeeder` as `ISeeder`. The class is declared under `Payouts/`, and `ISeeder` is listed, so the rule holds. A registration of a class from `Approvals/` in `PayoutsSetup` is reported.

**Evidence is what reduces uncertainty about whether the product does what its intent asks.** Azimuth has two kinds of evidence: Checks and reviews. A structure rule is not evidence, and it is never part of a Check. It says whether the code is built in the agreed way. Inside a managed folder, a broken structure rule is a finding of structure lint, and the finding stops the merge. When a rule keeps a choice of a Requirement true, the review reads the choice, and structure lint enforces it. A narrowing that depends on a rule is not used while the rule has no current pass, so more Checks are owed.

A test of files by their own tool, such as helm-unittest, is an ordinary Check and not a structure rule.

### Declared facts

**A fact is a row of a relation,** which is a table with fixed columns. The structure profile declares which calls a graph builder records as facts, in a `[[fact]]` table with a call selection and columns. The builder does not record every call.

Example: the payouts profile records every call a test makes through `HttpClient`, with its route.

```toml
[[fact]]
name = "http_call"
select = [{ call = { receiver = ["System.Net.Http.HttpClient"] } }]
columns = { method = "callee_name", route_at_call = "argument_form:0", route = "argument_text:0" }
```

The test class `ListPayoutsTests` calls `client.GetAsync("/api/payouts")`. The builder reports one row of `http_call`, with the unit, the file, the line, the method `GetAsync`, `route_at_call` as `literal` and the route `/api/payouts`. A rule over facts reads such rows, for example to report a call that does not write its route at the call.

**The core and the graph builder publish built-in facts under reserved names, and a structure profile must not reuse a name.**

| Fact | One row for each | Columns |
| --- | --- | --- |
| `file_units` | file | `file`, `units`, which is a count, and `roles` |
| `package` | package of a project; in Rust the project is a Cargo package, and each of its declared dependencies is a package | `project` and `package` |
| `link` | link | `kind`, `address`, `from_component`, `from_side`, `to_component`, `to_side` |
| `resource` | edge between a unit and a resource | `kind`, `name`, `area`, which is the area of the resource, `edge_area`, which is the area where the edge was found, `unit` and `edge`, which is `defines` or `uses` |

**`where` tests the columns of a row.** It tests equality, a list, a glob on a path, and a number above or below a value. Example: the payouts rule "A file holds one unit" reads as follows.

```toml
forbidden = { fact = "file_units", where = [{ file = { glob = "**/*.cs" }, units = { above = 1 } }] }
```

**`allowed` over a fact names a `column` and its `values`.** Example: `allowed = { fact = "package", column = "package", values = ["MediatR", "FluentValidation"] }` reports every other package.

**A column that the fact does not have is a reading error.** A test of such a column would never match, and the rule would report nothing. Example: `where = [{ fiel = { glob = "**/*.cs" } }]` over `file_units` is refused, because its columns are `file`, `units` and `roles`.

**The columns of a declared fact are the keys of its `columns`, and `unit` and `file`.** Example: `where = [{ file = { glob = "src/Infra/**" } }]` over `low_level_http` keeps the calls in that folder. A rule does not test `line`, because a line number changes whenever code moves.

**A rule over a fact that the structure profile does not declare and the core does not build in is a reading error.** Example: `forbidden = { fact = "low_level_htp" }` is refused, because no fact has that name.

**A `guarded_by` that names no rule of the structure profile is a reading error.** A wrong id would leave the finder unguarded, and it would never narrow. Example: `guarded_by = ["tests-use-no-lower-level-htp"]` is refused, because no rule has that id.

**A shape that only some languages have is a declared fact of the builder that knows the language, and never a form of the core.** Example: the .NET graph builder records whether a class that implements `IEndpoint` is nested in a static class, and a rule over that fact requires it.

### Three kinds of enforcer

|  | Compiler | Static enforcer | Dynamic enforcer |
| --- | --- | --- | --- |
| How it works | The violation does not compile | A tool reads the code without running it | Something observes the application while it runs |
| Covers | All code | All code, also code no test runs | Only what ran |
| Runs | Always | Before every plan | Inside a launch |

**Static is preferred** wherever the rule can be seen in the code. Dynamic is for what shows only at run time.

**All enforcers share one contract:** a command and a uniform report with pass or fail, items examined and violations.

Example: structure rules of the payouts product.

| Rule | Home | Enforced by |
| --- | --- | --- |
| Only tests, apparatus and global units reference an operation | core | Static enforcer |
| An `Endpoint` can only map routes | structure profile | Compiler, through the `IEndpointRouteBuilder` parameter |
| A file holds one unit | structure profile | Static enforcer |
| A test class belongs to exactly one slice, by name | structure profile | Static enforcer |
| A capability setup contains only readable registrations | structure profile | Static enforcer |
| Start-up succeeds and routes do not collide | structure profile | Dynamic enforcer, the start-up guard |
| The need finders see every link that a test reaches | structure profile | Dynamic enforcer, the harness log |

### The two dynamic enforcers

**The start-up guard** starts the application once and validates the route table.

- Its inputs are all feature files and the inventory of types.
- It gives one verdict per suite and tree, kept by fingerprint like a Check's result.
- The suite's kept results count only if the guard has a valid pass for the same tree.

With the guard, another slice's file is not an input of a slice's Check. Adding a slice runs the guard once and keeps the results of all other slices.

**The harness log** records, per test, the links that the test reached, as the host saw them, and which configuration values the host reported. It is the cross-check of the need finders. The core compares those links with the needs that the finders read from the test's code and from the apparatus it reaches. It also compares them with the needs that the finders read from the code that the test reaches. A link that the finders did not read is a finding of structure lint, and the finding names the test and the link. The Checks of that test do not narrow until a finder sees the call. The test's own result stands. Example: a test of `ApprovePayout` also sends `GET /api/payouts/{id}` through a helper that no `[[need]]` entry reads. Lint names the test and `api: GET /api/payouts/{id}`, and the Checks of the test stay unnarrowed.

**The harness log covers the tests whose host runs in the test process.** Such a test may reach several routes, so a journey there needs no exception. A test against a running stack needs its identity in each request, and that comes later. End-to-end tests are journeys against a running stack, so the log does not cover them yet. Example: the log covers a test of `api` that creates a payout and then approves it, and not a browser journey of `website`.

**The harness log travels with the results and is kept in them.** `Azimuth.Context` records each link that an in-process host serves during a test, with the name of the test, and writes the records into the subfolder `links/` of the folder that `AZIMUTH_READS` names. It records routes, and the links of a published kind that the host's route table shows, such as a gRPC method. The adapter puts them into its report as `links`, one entry for each test, with `test` and `links`. Each link has `kind` and `address`, and the address is in the kind's own form, as in a `Link:` line. `result-1` keeps `links` in its body, so the log lives in the store beside the result. Structure lint and the planner read the links of the latest result of each Check. Example: the result of a Check of `ApprovePayout` holds the test `ApprovesAPendingPayout` with the links `{ "kind": "route", "address": "api: POST /api/payouts/{id}/approve" }` and `{ "kind": "route", "address": "api: GET /api/payouts/{id}" }`.

**A link counts as read when a need that a finder read from the test, from apparatus it reaches or from code it reaches, meets the link as it would meet an offer.** The link holds the route as the host's route table shows it, without the constraints of its parameters. Example: the link `api: POST /api/payouts/{id}/approve` is read by the need `api: POST /api/payouts/42/approve` and by the need `api: POST /api/payouts/{}/approve`.

**A need in code that the test reaches reads a link too.** The code that a test reaches is what the code part would hold for that test alone: global code and what it uses, and the units that the test reaches by needs and references. So the link of a call that one host in the test process makes to another is read when a finder reads the call in the calling host. Example: a test of `ApprovePayout` starts `api` and `partners` in its process, and its suite lists both under `starts`. `ApprovePayout` calls `POST /api/partners/{id}/notifications` of `partners`, and the `[[need]]` entry `api-calls-partners` reads the call. Both hosts use `Azimuth.Context`, so the log holds `partners: POST /api/partners/{id}/notifications` under the name of the test. The test reaches `ApprovePayout` by its need, so the need in `ApprovePayout` reads the link. Structure lint reports nothing, and the Checks of the test narrow. The unit of `partners` that offers the route joins their code part.

**A need reads a link only from code that the test reaches in the graph.** Example: a test of `ApprovePayout` builds its URL from a variable that the builder cannot read, so the test reaches no unit of `api` by that call. Structure lint names `api: POST /api/payouts/{id}/approve` and `partners: POST /api/partners/{id}/notifications`, although a finder read the call in `ApprovePayout`. Both findings go once the builder reads the test's call.

**The finding of an unread link stands at the file and the first line of the test.** It stops the merge inside a managed folder, as every finding of structure lint does. Example: the test `ApprovesAPendingPayout` lies in a managed folder, so its unread link stops the merge.

**A link of a published kind that no need finder declares leaves the Checks of its test unnarrowed.** The finding names the test, the link and the kind that no `[[need]]` entry declares. Example: the host of `api` serves the gRPC method `payouts.v1.Payouts/Approve` during a test, and no `[[need]]` entry declares `kind = "grpc"`. Structure lint names the test, the link and the missing finder of `grpc`.

**Messages join the harness log with the message link kind.** A consumer often handles a message outside the flow of the test that published it. So the library puts the test's name into a header of each message it publishes, and the consumer reads it back. A test against a running stack needs the same identity. Example: a test of `ApprovePayout` publishes `PayoutApproved`, and the consumer in the same process records that link under the test's name.

**A report without `links` leaves the comparison undone.** The Checks are planned from the need finders alone, and structure lint says once for each suite that no harness log arrived. Example: a suite whose host does not use `Azimuth.Context` gets one line from structure lint, and its Checks still narrow by the finders.

`adapter-report-1` gains `links`, and `result-1` gains `links` in its body. Both keep their numbers, as the context fields did.

The cost. A log of a large suite makes every result bigger. Only links are kept, without bodies or timings, so one entry holds a few lines.

Open: the route collision validation has to be written.

### Managed folders

**A team turns rules on folder by folder.** The structure profile lists its managed folders for each area it reads. `managed = ["."]` covers a whole area. Example: the payouts profile starts the area `api` with `managed = ["Payouts"]` and adds folders as their code follows the rules.

**Inside a managed folder every rule applies.** A broken rule is a finding of structure lint, unless the rule is declared `level = "warn"`. Inside a managed folder, a file that no kind claims is a finding of structure lint, and it takes the global fallback until a kind claims it. Outside managed folders, such a file is no finding, and it takes the global fallback.

**The graph builder names the files that no kind claims, among the files it reads.** A file that it does not read is no such finding. Example: in the managed folder `Payouts/`, `Payouts/Internal/Retry.cs` matches no kind and is a finding, and `Payouts/README.md` is none.

**Units of a code role outside managed folders take the global fallback.** So an edit of such a unit owes every Check of the suites that use its area.

**Tests and reached apparatus take no fallback, also outside managed folders.** An edit of a test owes only the Checks whose markers it carries, with the reason `test`. An edit of apparatus that a test reaches owes only the Checks whose tests reach it, with the reason `test`. Example: the payouts profile manages only `Payouts` in the area `api`, so `tests/Api.Tests` is not managed. An edit of `FakeBank` there owes only the Checks whose tests reach it, and an edit of `ApprovePayoutTests` owes only the Checks whose markers it carries.

**Apparatus outside managed folders that nothing reaches and no suite loads takes the global fallback.** Inside a managed folder such apparatus is a finding that stops the merge, and an edit of it owes only the floor. Outside them the finding only warns, so the fallback covers the edit, as it does for a unit of a code role. Example: a builder of test payouts in `tests/Api.Tests` that no test uses is shown with `(warns only)`. An edit of it owes every Check of the suites that use the area `api`.

**Outside managed folders, a structure rule only warns:** its findings are shown, and they fail nothing. A rule declared `level = "warn"` only warns everywhere. A new rule that does not pass in every managed folder yet is declared `level = "warn"` until it does. The trial mode of a provider gets its name at the server rung.

**The text output of structure lint marks each finding that only warns.** The line of such a finding ends with `(warns only)`, and the last line counts the findings and those that stop the merge. Example: a profile has one rule with `level = "warn"`. In a managed folder, structure lint finds one break of that rule and one break of an enforced rule. It marks the first finding with `(warns only)` and ends with `structure lint: 2 findings, 1 stops the merge`.

**No baseline lists single violations.** A folder is managed or it is not. Example: `Approvals/` of `api` still has slices that call each other. The team leaves it out of `managed` and lists no exception for any of those calls.

### Guidance on rules

**Only structure rules carry guidance. A kind has none of its own.** Every structure rule may carry `author_guide`, for the authoring agent, and `reviewer_guide`, for the reviewing agent. A convention that a machine cannot check is a rule with `level = "review"`. It has `says`, `author_guide` and `reviewer_guide` and no verdict. It guides and is judged, and it is not checked.

**A rule names where it applies with `applies_to`:** kinds, roles or managed folders. Example: `applies_to = { kind = "slice" }`. A rule with no `applies_to` applies to the whole area of its structure profile.

**An `applies_to` that names nothing of the area is a reading error.** Its guides would stand in a group that no agent reads. Example: `applies_to = { kind = "slcie" }` is refused, because the structure profile has the kind `slice` and no kind `slcie`.

**`applies_to` places the guides of a rule, and it does not narrow the verdict.** The form of the verdict names what is judged, and inside a managed folder every rule applies. Example: the rule `tests-use-no-lower-level-http` has `applies_to = { role = "test" }`, and its verdict still judges the rows of apparatus, because `in_roles` names both roles.

**`azimuth structure guide <area>...` prints the kinds and the rules of the structure profile of each area.** It lists each kind with its role and its path patterns, or says that the kind is matched by code. Then it prints every rule, also a rule with no `author_guide`. A rule prints its id, its `says` and its `author_guide`. A rule of a concern file also names that file. Example: the kind `slice` of `api` prints as the role operation and the path pattern `{Domain}/{Name}.cs`.

**An area that the project file does not declare, or no area at all, is a wrong argument.** The command ends with status 2. For an area with no structure profile, the command says so and ends with 0. Example: in `payouts-cli`, `azimuth structure guide payouts-cli` says that the area has no structure profile.

**The rules stand in groups: each kind, each role, each folder, and the whole area.** A rule stands in the group of each kind, role or folder that its `applies_to` names. A rule with no `applies_to` stands in the group of the whole area. Within a group the rules keep their order in the profile. Example: `one-unit-per-file` stands in the group of the kind `slice`.

**The core rules stand in the group of their role,** each with a `says` and an `author_guide` that the core holds. Example: the group of the role operation holds "Only tests, apparatus and global units reference an operation", with the guide "Do not call another operation. Move what both need into shared code."

**A finding of structure lint carries the rule's `says` and its `author_guide`.** Example: a test that opens a socket gets the finding of `tests-use-no-lower-level-http` with "Send the request with HttpClient and write the route at the call."

**Every session that writes a plan or code runs `azimuth structure guide` for the areas that the change touches, before it starts.** The `azimuth-change` skill says so in the Intent step, before the plan, and at the start of the Build. A session that took over the change after the Intent stop has not read the guide, so it runs the command again.

Example: the payouts profile has these two rules.

| Rule id | `applies_to` | Checked | `author_guide` | `reviewer_guide` |
| --- | --- | --- | --- | --- |
| `one-unit-per-file` | `{ kind = "slice" }` | yes | Write each operation as one slice in its own file `{Domain}/{Name}.cs`, with its endpoint, request and handler. | Does the slice do one operation? |
| `slice-named-for-the-action` | `{ kind = "slice" }` | no, `level = "review"` | Name the slice for what the caller does, such as `RefundPayout`. | Would the caller recognize the name? |

An agent is about to plan refunds. It runs `azimuth structure guide api` before it writes the plan. The kind `slice` has the path pattern `{Domain}/{Name}.cs`, and both rules stand in its group. The plan adds the slice `Payouts/RefundPayout.cs`, and not a method in `ApprovePayout.cs`. When an entry in `realization.md` then names `Unit: file Payouts/RefundPayout.cs, in api`, lint reports it and says to write `slice Payouts/RefundPayout, in api`.

### The structure profile file

**A structure profile is one TOML file.** An area names it with `profile`, see Project topology. So the structure profile has no key for its folders or its component. Example: `azimuth/structure/api.toml` of `payouts` reads the files of the area `api`, and it offers the routes of the component `api`.

**A structure profile may include concern files with `include`.** A concern file holds the kinds, facts, finders, `[[reads]]` and rules of one concern, such as vertical slices, validation or EF Core. The core joins the structure profile and its concern files into one structure profile for the area, with one graph builder. Example: `azimuth/structure/api.toml` says `include = ["azimuth/structure/vertical-slices.toml", "azimuth/structure/validation.toml", "azimuth/structure/ef-core.toml"]`.

**The structure profile comes first, then its concern files in the order of `include`.** That order decides which kind is tried first. A kind name or a rule id in two of the files is a reading error, so no file overrides another. A rule may name a kind of another file. Example: a rule of `ef-core.toml` speaks about the kind `slice` of `vertical-slices.toml`.

**Only the structure profile holds `managed`, `[builder]` and `include`.** Each of them in a concern file is a reading error, so a concern file includes no other file. The lists `link_kinds` and `extension_points` join across the files. Example: `validation.toml` with a `[builder]` table is refused.

**Later, `include` also names the structure part of a package.** It is pinned by digest, as Rules for packages says. Until then a team keeps its concern files in its repository.

**An unknown key is a reading error.** The graph builder that the structure profile names reports an unknown key that only it reads, and that is a reading error too. Example: `discoverd_through` on a kind is refused.

**A graph builder also refuses a key, a selection or a value form that the tables mark for another language.** A kind with such a key would match nothing, without a word. Example: the .NET graph builder refuses `fn_attribute` on a kind of `api`, and the Rust graph builder refuses the selection `statements`.

**The core rules are always on.** A structure profile does not list them. Example: the payouts profile has no entry for "only tests, apparatus and global units reference an operation".

**The core rules about code are eight.** Only tests, apparatus and global units reference an operation. A file holds no units of a code role together with units of the role test or apparatus. A kind claims every file that the graph builder reads in a managed folder. Unreached code is a finding. Apparatus that nothing reaches and no suite loads is a finding. A marked test stands in a unit of the role test. An area of no component offers nothing. Code references only areas of its own component and library areas. `azimuth structure guide` prints each of them in the group of every role it judges, the rule on markers in the group of the role test, and the rule on unclaimed files in the group of the whole area. It prints the rule on offers in the group of the whole area too, and only for a library area. Example: the rule on unreached code stands in the groups of the roles operation, private and shared.

The texts and groups of the core rules, where `says` is the rule itself:

| `says` | Groups | `author_guide` |
| --- | --- | --- |
| Only tests, apparatus and global units reference an operation. | operation, setup, shared, private | Do not call another operation. Move what both need into shared code. |
| A file holds no units of a code role together with units of the role test or apparatus. | operation, shared, private, global, setup, test, apparatus | Write tests and test helpers in files of their own. In Rust, write `#[cfg(test)] mod tests;` and put the tests in `tests.rs` in the folder of the module. |
| A kind claims every file that the graph builder reads in a managed folder. | the whole area | Put a new file where a kind of this area matches it. When no kind fits, ask for a new kind before you write the file. |
| Unreached code is a finding. | operation, shared, private | Reference new code from the code that uses it, or delete it. Code that a suite loads by path needs a `loads` entry on that suite. |
| Apparatus that nothing reaches and no suite loads is a finding. | apparatus | Delete test helpers that no test uses. A helper that a runner loads by path needs a `loads` entry on its suite. |
| A marked test stands in a unit of the role test. | test | Put a marker only on a test, in a file that a kind of the role test claims. |
| An area of no component offers nothing. | the whole area | Map a route and write its handler in an area of the component that serves the route. |
| Code references only areas of its own component and library areas. | operation, shared, private, global, setup | Call another component over a link. Put code that several components use into a library area, which no component lists, and keep that code free of references to any component. |

**Structure lint reports a marker that stands in a unit of a role other than test.** The finding stands at the marker's file and line. A marker that stands in no unit, in a file that no kind claims or outside every unit of its file, is a finding too. A marker in a file that the graph builder does not read gives no such finding. Example: a suite that runs through the command adapter keeps its marker in a shell script, which the .NET graph builder never reads. Example: `src/payouts/approve_payout.rs` of a Rust service keeps its tests in `#[cfg(test)] mod tests { … }`, and no test kind matches the module. The marked tests sit inside the operation unit, and structure lint reports each marker. Where a test kind matches the module, the file holds an operation and a test, and structure lint reports the file. The fix is the line `#[cfg(test)] mod tests;` in the slice, with the tests in `src/payouts/approve_payout/tests.rs`, where a test kind matches them.

**Every path in a structure profile starts at the root of the repository,** as in a discovery. Example: in `payouts` the code of `api` stands at the root, so the slice that approves a payout is the path `Payouts/ApprovePayout.cs`, and its tests stand under `tests/Api.Tests`.

The top level:

| Key | Holds | Required or default |
| --- | --- | --- |
| `managed` | the managed folders, such as `["Payouts"]`; `["."]` is the whole area | default: none |
| `link_kinds` | the further link kinds that the structure profile publishes, such as `["grpc"]` | default: none |
| `extension_points` | the service types that a setup may register although they are declared outside its folder, such as `["Payouts.Common.ISeeder"]` | default: none |
| `[builder]` | the graph builder and the keys that only it reads | default: no graph builder |
| `include` | the concern files that the structure profile joins, in order, such as `["azimuth/structure/vertical-slices.toml"]` | default: none |
| `[[kind]]` | the structure kinds, in the order in which they are tried | default: none |
| `[[rule]]` | the structure rules | default: none |
| `[[need]]` | the need finders for calls | default: none |
| `[[fact]]` | the declared facts | default: none |
| `[[resource]]` | the resource finders | default: none |
| `[[reads]]` | the files that code reads by path | default: none |

`[builder]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `command` | the command that starts the graph builder, such as `"dotnet azimuth-graph-dotnet"` | required |
| `solution` | .NET: the solution file, such as `"Payouts.sln"` | required by the .NET graph builder |
| `workspace` | Rust: the `Cargo.toml` of the workspace or package that the graph builder reads, such as `"Cargo.toml"` | required by the Rust graph builder |
| `routes` | Rust: the web framework whose route registrations the graph builder reads as offers; `"axum"` | default: the builder reads no offers |
| `app` | TypeScript: the folder of the application's pages and route handlers | required by the TypeScript graph builder in an area of a component; a reading error in a library area |
| `exclude` | TypeScript: globs of files that the graph builder leaves out | default: none |
| `[[builder.convention]]` | TypeScript: a file convention, with `from` and `to`, which name kinds, and `in`, which is `folder` or `folder-and-above` | default: none; all three keys are required in an entry |
| `[builder.language_pages]` | TypeScript: the pages served under language prefixes, with `folder`, `prefixes` and `unprefixed_only` | default: no language prefixes; in the table `folder` is required, `prefixes` defaults to `[""]` and `unprefixed_only` to none |
| `[[builder.language_rewrite]]` | TypeScript: a folder that is served under another public address, with `segment` and `public_prefix` | default: none; both keys are required in an entry |
| `[[builder.metadata_route]]` | TypeScript: a file and the route that it serves, with `file` and `route` | default: none; both keys are required in an entry |
| `[[builder.test_call]]` | TypeScript: the function that declares a test, with `function`, `from`, which is its package, and `groups`, which are its members that group tests | default: none; `function` and `from` are required in an entry, `groups` defaults to none |

`[[kind]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `name` | the name of the kind, such as `slice` | required |
| `role` | one of the eight roles | required |
| `match` | which code is a unit of the kind, see the next table; all its keys must hold | required |
| `unit_name` | the name of a unit, with `{file}`, `{type}`, `{T}`, `{module}` or a part that `path` captures, such as `{Domain}/{Name}`; in Rust `{type}` is the crate, the module path and the item, such as `api::payouts::Approval`, and `{module}` is the module path, such as `api::payouts::approve_payout::tests` | required |
| `side` | the component side of the units, such as `"browser"` | default: no side |
| `measuring` | `true` for apparatus that decides what a test observes; only the role apparatus | default: `false` |
| `schema` | `true` for the units that together are the database schema of their component; only the role global | default: `false` |
| `discovered_through` | an interface or a list of interfaces through which start-up finds the units; only the roles operation and setup | default: none |
| `units` | TypeScript: `"file"` for one unit per file, or `"exports"` for one unit per exported function | default: `"file"` |
| `follow` | .NET: `"used properties"`, so that members are counted by use | default: every reference is followed |
| `reached_with` | .NET and Rust: `"T"`, the type argument of the implemented interface or trait, whose unit reaches this one | default: none |
| `serves` | TypeScript: `"page"`, `"route-handler"` or `"metadata-route"`, for units that offer routes | default: the units offer no route |

The keys of `match`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `path` | by path: a pattern or a list of patterns, such as `{Domain}/{Name}.cs` | default: any path |
| `implements` | .NET: by code, the types that implement one of these interfaces. Rust: the types that an `impl` of one of these traits names, such as `"api::Endpoint"` | default: not tested |
| `nested_implements` | .NET: by code, the types that hold a nested type that implements one of these interfaces | default: not tested |
| `derives_from` | .NET: by code, the types that derive from one of these classes | default: not tested |
| `method_attribute` | .NET: by code, the types with a method that carries one of these attributes, such as `"Xunit.FactAttribute"` | default: not tested |
| `dbset_of` | .NET: by code, the types that a `DbSet` of one of these database contexts holds | default: not tested |
| `any_type` | .NET: `true` for every type | default: not tested |
| `fn_attribute` | Rust: by code, the modules that hold a function with one of these attributes, such as `"test"` or `"tokio::test"`; an attribute matches as written or by the macro it resolves to | default: not tested |
| `cfg_test` | Rust: `true` for the modules that `#[cfg(test)]` gates | default: not tested |
| `run_by_start_up` | .NET: `true` for the types that start-up runs | default: not tested |
| `bound_as_options` | .NET: `true` for the types that are bound to configuration as options | default: not tested |
| `under_suite_path` | .NET: `true` for the files under the path of a suite | default: not tested |
| `directive` | TypeScript: by directive, such as `"use client"` | default: not tested |
| `only_function_exports` | TypeScript: `true` for a module that exports only functions | default: not tested |
| `no_jsx` | TypeScript: `true` for a module that draws no element | default: not tested |

`[[rule]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `id` | the rule id | required |
| `says` | what the rule asks, and why where that is not plain | required |
| `level` | `"warn"` or `"review"` | default: the rule is enforced, and inside a managed folder a broken rule stops the merge |
| `forbidden`, `required`, `allowed` | the verdict with its form, see Structure rules | exactly one; none with `level = "review"` |
| `applies_to` | where the rule applies: `kind`, `role` or `folder`, such as `{ kind = "slice" }` | default: the whole area of the structure profile |
| `author_guide` | the text for the authoring agent | default: none; required with `level = "review"` |
| `reviewer_guide` | the questions for the reviewing agent, written as questions | default: none; required with `level = "review"` |
| `planted` | the folder of the planted cases | every rule without `level` should have it; none with `level = "review"` |

Whether a rule is static or dynamic follows from its enforcer, and no key says it.

**A planted case is a file that breaks a rule on purpose.** Each file in the folder that `planted` names starts with a comment line that names the path where structure lint writes it: `azimuth-planted path=<path>`. Structure lint writes each planted case into the tree, runs the graph builder, and fails when the rule does not report it. A rule without `level` and without planted cases is a finding of structure lint. Example: a planted case starts with `// azimuth-planted path=tests/Api.Tests/OpensSocket.cs` and opens a `Socket` in a test.

**Structure lint writes all planted cases at once and runs the graph builder one more time.** It removes them afterwards, also when it is stopped, so the tree ends as it started. It removes them also on SIGHUP, which comes when its terminal goes away. A finding at the path of a planted case counts only as the proof of its rule. A planted case whose path already holds a file is a finding, and it is not written. So is a file of the folder whose first line names no path, or a path that leaves the repository. Example: `tests/Api.Tests/OpensSocket.cs` already exists in `payouts`, so structure lint reports the planted case of `tests-use-no-lower-level-http` and writes nothing there.

**A finding about the structure profile itself stops the merge, wherever the profile stands.** These are a rule without planted cases, a planted case that its rule does not report or that is not written, and a `[[reads]]` entry whose pattern matches no file or whose reader is no unit. The `file` of such a finding is the file where the entry stands, the structure profile or one of its concern files, and its `line` is the line where the entry starts. Example: the rule `tests-use-no-lower-level-http` loses its `planted` key. Structure lint fails with a finding at `azimuth/structure/api.toml`, on the line of its `[[rule]]`.

The forms of a verdict:

| Key | Holds | Required or default |
| --- | --- | --- |
| `reference` | a table with `from` and `to` | the form over references; a verdict holds `reference` or `fact` |
| `from` | in `reference`: a selection of units with `kind`, `role` or `path` | required |
| `to` | in `reference`: a selection like `from`, or a list of them, of which a unit matches any | required |
| `fact` | the name of a declared fact or of a built-in fact | the form over facts; a verdict holds `reference` or `fact` |
| `in_roles` | in `fact`: only the rows of units of these roles | default: every row |
| `where` | in `fact`: a list of tables that test columns; a row matches when it meets every test of one table | default: every row |
| `column` | in `allowed` over a fact: the column that is judged | required there |
| `values` | in `allowed` over a fact: the values that the column may hold | required there |

In `allowed` over a fact, `where` picks the rows that are judged. Example: `where = [{ project = "Payouts.Api.Tests" }]` judges only the packages of the test project.

A test of one column in `where`:

| Key | Holds | Required or default |
| --- | --- | --- |
| a value | equality, such as `{ member = "UserRole" }` | one test for each column |
| `glob` | the column holds a path that matches the glob, such as `{ glob = "**/*.cs" }` | one test for each column |
| a list, or `in` | the column holds one of the values | one test for each column |
| `not_in` | the column holds none of the values; a text names a list of the top level, such as `"extension_points"` | one test for each column |
| `above`, `below` | a number above or below a value, such as `{ above = 1 }` | one test for each column |
| `outside_folder_of_file` | `true`: the column holds a path outside the folder of the row's file | one test for each column |

`[[need]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `name` | the name of the finder, such as `tests-call-api` | required |
| `kind` | the link kind of its needs | default: route |
| `guarded_by` | a list of rule ids | default: none, and then the finder never narrows |
| `receiver` | the type that the call is made on; TypeScript writes `<package>:<Name>`, such as `"playwright-core:Page"` | one of `receiver`, `function`, `client`, `base` and `host` is required |
| `function` | the name of the called function, such as `"fetch"` | see `receiver` |
| `client` | the client name, such as `"bank"` | see `receiver` |
| `base` | the base that the path is joined to, such as `"WebsiteUrl"` | see `receiver` |
| `host` | the host of the address | see `receiver` |
| `methods` | the methods of `receiver` that the entry picks out, such as `["GotoAsync"]` | default: every method |
| `from_side` | the entry picks out only calls in units of this side, such as `"browser"` | default: any side |
| `component` | the component that the calls reach | default: the wiring says it |
| `verb` | the method of a call that names none | default: the call names it; a call that does not is unread |
| `address` | `path`, `glob` or `regex`, see Landing addresses | default: `path` |
| `route_argument` | the position of the argument that holds the path, from 0 | default: `0` |
| `options_argument` | TypeScript: the position of the options that name the method | default: no options, and the method is `verb` or GET |
| `verb_argument` | the position of the argument that holds the method, from 0, such as `0` for `client.request(Method::POST, url)` | default: the call names the method, or `verb` |
| `verb_call` | the call in the same chain whose first argument holds the method, such as `"method"` for `Request::builder().method("POST").uri(…)` | default: the call names the method, or `verb` |
| `spread_has_no_method` | TypeScript: `true` when options that are spread into the call never name a method | default: `false`, and such a call is unread |

`[[fact]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `name` | the name of the fact; not `file_units`, `package`, `link` or `resource` | required |
| `select` | a list of selections, see the next table; code that any one of them picks out gives a row | required |
| `columns` | each column with its value form | required |

A selection holds one of these forms:

| Key | Holds | Required or default |
| --- | --- | --- |
| `call` | calls, by `receiver`, `receiver_not` and `method` | each of the three is optional |
| `creation` | creations of an object, by `type` | `type` is required |
| `declaration` | declarations of types, by `implements` | `implements` is required |
| `argument` | .NET: arguments of a type, by `type`; `callee_outside_repository = true` keeps only calls of code outside the repository | `type` is required; the other defaults to `false` |
| `statements` | .NET: every statement of the methods named `in_method`, in units of the role `in_role` | `in_method` is required; `in_role` defaults to any role |
| `members` | .NET: the members of the types named `of_type_named` that are nested in a unit of the kind `nested_in_kind` | `of_type_named` is required; `nested_in_kind` defaults to any kind |

The value forms of a column:

| Key | Holds | Required or default |
| --- | --- | --- |
| `callee_name` | the name of the called method | one value form for each column |
| `callee` | the full name of the called method, or `new` and the created type | one value form for each column |
| `argument_form:<n>` | how argument `n` is written: `literal`, `interpolated`, `constant` or `none` | one value form for each column |
| `argument_text:<n>` | the text of argument `n`, where the graph builder can read it | one value form for each column |
| `type_argument:<n>` | type argument `n`; `first` and `last` are also read | one value form for each column |
| `only_argument_type` | .NET: the type of the argument of a call that has one argument | one value form for each column |
| `member_name`, `member_type` | .NET: the name and the type of a member | one value form for each column |
| `type_name` | .NET: the name of a declared type | one value form for each column |
| `container_kind`, `container_static` | .NET: what a declared type is nested in, and whether that is static | one value form for each column |
| `{ first_of = [...] }` | the first of several value forms that gives a value | one value form for each column |
| `{ call_on = T, reads = [...] }` | .NET: `true` when a statement is a call on a name of the type `T` and every column in `reads` was read | `call_on` is required; `reads` defaults to none |
| `{ declared_at = column }` | .NET: the file that declares the type in another column, or `outside` | one value form for each column |

**In Rust, the receiver of an associated function is its type, and the receiver of a free function is its module.** Example: `TcpStream::connect(addr)` has the receiver `std::net::TcpStream`, and `std::env::var("PAYOUTS_LIMIT")` has the receiver `std::env`. A selection `creation` picks out struct expressions.

**In Rust, a `format!` call is an interpolated text.** Each `{…}` placeholder is a hole, and a placeholder at the start is the base. Example: `format!("{base}/api/payouts/{id}")` in a test of `api` gives the need `api: GET /api/payouts/{id}` when an entry names `base = "base"`.

`[[resource]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `kind` | the kind of the resource, such as `setting` or `table` | required |
| `edge` | `"defines"` or `"uses"` | required |
| `select` | the selections of `[[fact]]` | exactly one of `select` and `files` |
| `name` | the value form that gives the name, such as `"argument_text:0"` | required with `select` |
| `files` | a glob of files | exactly one of `select` and `files` |
| `keys` | how the keys of those files are read, such as `"json"` | required with `files` |
| `separators` | the separators that make two spellings one name, such as `[":", "__"]` | default: none |

`[[reads]]`:

| Key | Holds | Required or default |
| --- | --- | --- |
| `files` | a pattern of files | required |
| `by` | the unit that reads them | required |

Example: a structure profile of the payouts `api`.

```toml
managed = ["Payouts"]

[builder]
command = "dotnet azimuth-graph-dotnet"
solution = "Payouts.sln"

[[kind]]
name = "start-up"
role = "global"
match = { path = "Program.cs" }
unit_name = "start-up"

[[kind]]
name = "slice"
role = "operation"
match = { path = "{Domain}/{Name}.cs" }
unit_name = "{Domain}/{Name}"
discovered_through = "Payouts.Api.IEndpoint"

[[kind]]
name = "slice-test"
role = "test"
match = { method_attribute = "Xunit.FactAttribute" }
unit_name = "{type}"

[[fact]]
name = "low_level_http"
select = [
  { call = { receiver = ["System.Net.Sockets.Socket"] } },
  { creation = { type = ["System.Net.Sockets.Socket"] } },
]
columns = { api = "callee" }

[[rule]]
id = "tests-use-no-lower-level-http"
says = "A test reaches api through HttpClient, so that Azimuth can read what it calls."
forbidden = { fact = "low_level_http", in_roles = ["test", "apparatus"] }
planted = "azimuth/structure/planted/tests-use-no-lower-level-http"
author_guide = "Send the request with HttpClient and write the route at the call."

[[need]]
name = "tests-call-api"
receiver = "System.Net.Http.HttpClient"
component = "api"
guarded_by = ["tests-use-no-lower-level-http"]

[[resource]]
kind = "setting"
edge = "uses"
select = [{ call = { receiver = ["Microsoft.Extensions.Configuration.IConfiguration"], method = ["GetValue", "GetSection"] } }]
name = "argument_text:0"
separators = [":", "__"]
```

### One package format

A package is a folder with declarations, commands, libraries and guidance. It has four optional parts.

| Part | Adds |
| --- | --- |
| Structure | Kinds, their roles, rules and enforcers |
| Method | Nouns with schemas, a library per stack, the report its tests attach, defaults |
| Content | Patterns, each a folder that a team copies into `azimuth/patterns/` |
| Stack support | Adapters and input providers for a test runner, build tool or language |

**A method's nouns are unknown to the core.** The core validates a noun against its package's schema and knows none by name. Surface, place and step library are such nouns.

**A Surface is all units of a structure kind.** It links structure to Checks of the form "for every unit".

### Rules for packages

- **Open to teams.** First-party packages use the same format.
- **Published through git or a package manager.** No Azimuth registry is needed.
- **Pinned by digest.** The digest is part of the fingerprint, so changing a package makes the affected results owed.
- **Names carry an owner prefix.** The prefix `azimuth.` is reserved.
- **Enforcers are proven with planted cases.** A package ships examples that break each rule, and its enforcers must report every one.
- **A package may make passing stricter, never looser.**
- **Content is copied, never pinned.** A pattern from a package is copied into `azimuth/patterns/` and from then on is the team's own, with its own approval. The pin by digest covers only the parts that run.
- **A package states which Azimuth version it is built for.** The core refuses one it cannot interpret.

**What a package cannot change:** the fixed vocabularies, the roles, the enforcer contract, the report format, and the rule that only an input provider decides whether a result is kept.

### Stack support

**The core knows no language.** It knows files, hashes, the model and a few report formats. Stack support answers in those formats, through commands or the report callback of a component.

| Contract | Answers | One per |
| --- | --- | --- |
| Adapter | Which tests exist and which Check ids they carry. How to build and run them. What happened | Test runner |
| Input provider | Which files a suite depends on | Build tool or language |
| Structure part of a package | Which units exist, and whether the rules hold | Architecture on a stack |
| Step library | Which steps a test ran, with their roles | Language |
| Report of a component | Its name, whether applying was possible at start, and each mapped key's value, source and time read | Component, through the library of its stack |

**A contract fixes how its report is obtained and its format, documented and versioned.** The adapter, provider and structure contracts use commands; the step library records steps; the report of a component comes from its callback or its declared path. It is not a plugin compiled into the core. An implementation can be written in any language.

**One library per stack applies values and gives the report of a component.** The component registers its name, a condition under which applying is possible, and an explicit mapping of every key it uses to its own setting. The mapping reads and writes that setting. No rule derives a setting from a key, and the library knows no types and reads no project file. The core and server interpret its text values by `execution-context.toml`.

**The library speaks of keys, sources, values, applying and reports, and knows no testing.** It opens no port and makes no connection out. Its callback returns the report; the component exposes it under the rules of a door it already has, at its declared `report` path. The same report is used in a launch and a deployment. The library never guesses applying from an environment name. The component's code gives the condition. It is evaluated once, at start, before applying. A later change to the condition changes neither `applying` nor the applied values.

**A source reads a key's current value and where it came from, and applies a value in this process.** The library applies only when its condition held at start. At start, when its condition holds, it reads `AZIMUTH_CONTEXT` and applies the value of each mapped key the variable names. Without the variable it applies nothing. A variable that is not one JSON object of text values stops the start with an error that names it. It ships one source over the stack's configuration, used for each key with no other registered source. The source that applies Azimuth's values is added last among the configuration's sources, so its value wins. A later source that wins is reported as an override. The library reads every mapped key again whenever its callback is called, including a value that can change while it runs. A team that reads a flag service, a database or another store registers its own source for those keys. Azimuth ships no flag-service integration and requires no OpenFeature integration.

**The libraries are `Azimuth.Context` for .NET and `@azimuth-sh/context` for Node.** The .NET source reads and writes the mapped configuration path through a configuration provider. The Node source reads the mapped name from `process.env` and applies by writing that name there. It keeps the origin of its applied text; if the current text differs, it reports the environment as a later source. An application's other configuration store needs a registered source of its own. Both packages use the release's version and carry their license, site, source repository and a short readme explaining registration, mapping and reporting. They name the same license, site, repository and author as the adapters.

The cost. Each component carries the library in production too, and settings read before registration need an earlier hook. A custom source can report a value the product code does not read. For Node, a later writer of the same text cannot be distinguished from the applied value in `process.env`.

Example: `api` maps `payouts.instant` to `Features:Payouts:Instant`; `website` maps it to `FEATURE_INSTANT_PAYOUTS`. Applying is possible only under each component's own explicit condition. The launch's value reaches both settings. A key served by a flag service instead uses the team's source, with both read and apply operations.

```csharp
using Azimuth.Context;

var context = builder.Configuration.AddAzimuthContext(
    "api",
    applyingWhen: () => Environment.GetEnvironmentVariable("PAYOUTS_TEST_STACK") == "1",
    map => map
        .Key("payouts.instant", "Features:Payouts:Instant")
        .Key("payouts.region", new RegionFlagSource(flags)));

app.MapGet("/internal/azimuth", () => Results.Text(context.Report(), "application/json"));
```

`AddAzimuthContext` registers the component and adds the source that applies Azimuth's values last among the configuration's sources. `Key` with a configuration path uses the shipped source; `Key` with an `IContextSource` uses a team's source, which has `Read()`, giving a `ContextRead` with `Value`, the current text, and `Source`, a `ContextSource` with `Name` and `Precedence`, and `Apply(text)`. `Precedence` is the report's own text, `before azimuth`, `azimuth` or `after azimuth`, and `Value` or `Source` is `null` when absent. `Report()` returns the report as JSON text.

```js
import { registerAzimuthContext } from "@azimuth-sh/context";

const context = registerAzimuthContext("website", {
  applyingWhen: () => process.env.PAYOUTS_TEST_STACK === "1",
  map: {
    "payouts.instant": "FEATURE_INSTANT_PAYOUTS",
    "payouts.region": regionFlagSource(flags),
  },
});

app.get("/internal/azimuth", (req, res) => res.type("application/json").send(context.report()));
```

`registerAzimuthContext` registers the component and, when its condition holds, applies each stated value by writing its mapped name to `process.env`. A key mapped to a name uses the shipped source; a key mapped to an object with `read()`, giving `{ value, source }` with `source` as `{ name, precedence }` in the report's own words, either `null` when absent, and `apply(text)` uses a team's source. `report()` returns the report as JSON text.

**The report of a component has format `1` and reports exactly its mapped keys.** It carries `component`, `applying` and `context`. It carries no identity of its instance and no mark of a launch. A new part is added under the same path; a change to an existing part raises the format version.

| Field | Holds |
| --- | --- |
| `format` | `1` |
| `component` | the name from registration, which the reader compares with the expected component |
| `applying` | `possible` when the registration's condition held at start, otherwise `not possible` |
| `context` | an object of mapped product keys |
| Each key | `value`, text or `null` when absent; `source`, or `null` when absent; `read`, the UTC time it was read |
| `source` | `name`, and `precedence`: `before azimuth`, `azimuth`, or `after azimuth`. These say that Azimuth's value would win, that this is its applied value, or that this source wins over it |

**A launch accepts a stated value only with source precedence `azimuth` and applying `possible`.** If applying is `not possible`, the cause is "applying is off". If possible and the source precedence is `before azimuth`, the cause is "the context never reached the component". If the precedence is `after azimuth`, the cause names the overriding source. If the precedence is `azimuth` and the value differs from the stated value, the cause is "the reported value differs from the stated value". A correct value from configuration alone is insufficient. An absent value or source is reported as absent. The report never needs a field saying whether a launch's variable arrived.

**A listed component that reports no value for a key, or reports a key it is not listed for, gives a finding in its report's reader.** In a launch the comparison still covers only stated keys. The library reports its mappings, not what it thinks the declaration ought to hold.

The cost. The name is written in both topology and registration; lint sees only the first. Every reader checks the report's format. A later source must tell its position relative to Azimuth even outside a launch.

Example: the callback of `api`, also exposed at `/internal/azimuth`, returns:

```json
{ "format": 1, "component": "api", "applying": "possible",
  "context": {
    "payouts.instant": { "value": "true",
      "source": { "name": "azimuth", "precedence": "azimuth" },
      "read": "2026-11-24T10:15:00Z" },
    "payouts.region": { "value": "no",
      "source": { "name": "configuration", "precedence": "before azimuth" },
      "read": "2026-11-24T10:15:00Z" }
  } }
```

**The contract of a test adapter is one document in and one document out.**

| Part | Rule |
| --- | --- |
| Starting it | the core starts the adapter's command from the project file, with no arguments |
| Request | one JSON document on the adapter's standard input |
| Report | one JSON document on its standard output. The runner's own output goes to standard error |
| Verbs | `discover` finds test projects under a folder, for `azimuth init`. `run` builds a suite, lists its tests and runs the ones asked for |
| Status | 0 when a report was written, also when tests failed. Anything else means the launch crashed |
| Formats | `adapter-request-1` and `adapter-report-1`, named with a word and a number as everywhere |

A report always lists every marked test of the suite, also the ones not asked for. That is the list the launch compares with the markers lint found in source. A test is the thing that carries the marker: a test with many data rows is one entry, and it failed if any row failed. The adapter reports what happened and judges nothing. Per test it says `passed`, `failed`, `skipped` or `not_run`, with a duration, and whether the Check passed is the core's rule. A build that fails is a report too, with `"build": "failed"` and no tests.

**A test that the runner runs several times under different settings is one entry as well.** Playwright runs each test once per browser project of its config. The entry failed if the test failed in any of them, it passed only if it passed in all of them, and its duration is the sum. The contract needs nothing new.

When the test neither failed in one of them nor passed in all, the entry is `not_run` if one of them did not run it, and `skipped` otherwise.

The cost. The result does not name the browser, so a person reads the runner's output to learn which one failed. And removing a browser from the config weakens the proof quietly: it is an edit inside the suite's folder, so class C, and it is not reported as rigor lowered, because no marker and no Check went away.

Example: the Playwright config of `payouts` has one browser project, `chromium`. If the team adds `firefox`, the config changed inside the suite's folder, so every Check of that suite is owed and runs again in both browsers. A journey that passes in Chromium and fails in Firefox is one failed test.

**An adapter reports the first attempt of each test and turns the runner's own retries off.** It is a rule of the contract, for every adapter. A test that fails and then passes inside one launch is a fail and a pass on one fingerprint, which is a contradiction, and a runner that retries hides the fail. The adapter owns the runner's command line, so it turns retries off whatever the runner's configuration says. Running again belongs to the core, where every attempt is a result. The runner's own setting keeps its meaning for a person who starts the runner by hand.

**An adapter reports the runner's own verdict of a test.** A runner can know more than whether the body of a test threw. In Playwright a test marked `test.fail()` is expected to fail: when its body fails the runner counts it as passed, and when its body passes the runner counts it as failed. The adapter reports what the runner counts, for the first attempt.

**A runner error outside any test is a crash.** A global setup or teardown that throws, or a web server that does not start, belongs to no test, and the runner ends with a failure and names the error. The adapter then ends with a failure and writes no report, also when every test passed. The launch is `crashed` and gives no results.

The cost. Every unstable test shows as a failed Check. On the core rung nothing is recorded across CI jobs, so a team sees more failed jobs and runs them again by hand.

Example: the Playwright config of `payouts` sets `retries` to 2 in CI. A journey test times out once because the stack started slowly, and passes on the second attempt. The runner calls it flaky and the job passes. Under the rule the adapter passes `--retries=0`, and the Check failed in that job.

**The code under test is built and started by the launch.** An adapter does not let the runner use a process that was started before it. Otherwise a test can pass against a server from another branch, and the pass is stored under the fingerprint of the current tree. Nothing can detect that afterwards. The exception is a Check on a running system, where the place is a declared facility.

**Before it starts anything, an adapter looks at each address of a component in `starts` that is known before the start.** It is a rule of the contract, for every adapter, in every launch, also one with no condition. If one answers, it runs no test, reports the tests as `not_run`, and reports "something else answers there" for that component. The look covers every address before the adapter decides, so each component whose address answers has that error. The adapter then starts nothing, and every other component is listed with no reads. Each adapter finds only the addresses its own runner's configuration names; `project.toml` gives the report path. Playwright uses its `webServer` entries. A component's entry is the one whose `name` is the component's name. Its address is the origin of the entry's `url`, or `http://localhost:<port>` when the entry gives only `port`. A component in `starts` with no such entry has a missing address. So has a component whose entry gives neither `url` nor `port`. A config in which two entries have the name of one component is refused: the adapter runs nothing, says why, and the Checks get no result. An address must be the same at every evaluation of the config. The adapter evaluates the resolved config twice, each time in a fresh process, and a config that gives a component a different address the second time is refused in the same way. A host inside the test process has no address. For `localhost` the look covers both `127.0.0.1` and `::1`. An address answers when a TCP connection to its host and port is accepted. An address learned only after the start, such as a free port chosen then, needs no look. A wrong address in the runner configuration is the suite's bug.

The Playwright adapter refuses a config that would reuse a server, and a config that starts none. It reads the resolved config before it runs anything. If `reuseExistingServer` is true, or there is no `webServer` entry, it runs nothing and says why, and the Checks get no result. Playwright has no command line flag for reuse, so the adapter cannot switch it off as it does with retries. With reuse off, Playwright itself stops when the port is already taken.

**A refusal is a launch with no report.** The adapter writes the reason to standard error and ends with a status other than 0. The launch reads `crashed`, and its Checks are owed with the reason `no result`. The report has no place for a refusal, and a word of its own would change the contract.

**For a runner with no build step, a suite whose tests cannot be listed is a failed build.** The Playwright adapter reports `"build": "failed"` and no tests when the runner cannot list the suite, for example after a syntax error in a test file. The effect is the one of a .NET build that fails: every Check of the suite is owed.

The cost. Every local launch of a Check that needs the whole stack pays a full start of it, which pushes such Checks to CI. And the rule is only as strong as each adapter. The word `crashed` now covers an adapter that broke, an adapter that is missing and a config that was refused, so an agent that reads only `run-1` cannot tell them apart and reads standard error.

Example: the config of `payouts` turns reuse on outside CI when one environment variable is set. A developer keeps the stack running for manual work and starts `azimuth run` for a journey. The adapter refuses and names the setting. With reuse off, Playwright stops because the port is taken. Either way the developer stops the stack first, or the team gives the test stack a port of its own.

**A test that needs a second stack built builds it in its own set-up.** An adapter builds the suite of its own stack and knows no other. So a test of one runner that starts an application of another stack builds that application before it starts it. The core gets no command that prepares a suite, because it knows no tools, and a prepared build that somebody declared fresh is the setting the rule above forbids. The suite declares a facility for what the build needs.

The cost. Every launch of such a test pays the other build. A machine without the facility cannot run the suite, so a project may give these tests a suite of their own.

Example: two tests of the API test project of `payouts` start the built `website` and watch what reaches the API. With the build in their set-up they cannot pass against the `website` of yesterday. Before, they ran only behind an environment switch and used whatever build lay in the folder.

The request goes through standard input and not through arguments, because a lane may ask for hundreds of Check ids, and command lines have length limits and quoting rules that differ between systems.

The `discover` request holds `format`, `verb` and `folder`. Its report holds `format`, `adapter`, and `projects`, each with a `path`.

**Contexts add fields to `adapter-request-1` and `adapter-report-1` and keep both numbers.** The run request gains `condition`, the same object of normalized text values as `AZIMUTH_CONTEXT`, and `components`, one entry with `name` and `report` path for each component in `starts` that declares a `report`. The report gains `components`, a list with the expected `name` and `reads` for each component collected. Each read has `phase` and either `report`, the document as read, or `error`, the cause it could not be read. The phases are `start` and `stop` for a component in its own process, and `built` and `disposing` for a host inside the test process. Several hosts may give several pairs of `built` and `disposing` reads for one component. The core tells a host from a separate process by the phases of its reads. A component whose reads have `built` or `disposing` needs at least one of each and as many `disposing` reads as `built` reads; any other component needs a `start` and a `stop` read. A component with reads of both kinds in one launch is a report the core cannot read. A component that answered before start instead has `error: "something else answers there"` and no reads, and the report lists the tests as `not_run`. Only components needed by a nonempty condition are required to have reads. A component in `starts` with no `report` gets no entry and gives no reads.

**A report with no `components` leaves Checks with a condition owed with "context not applied: the adapter reports no components".** Checks with no condition keep their results. The core cannot tell an old adapter from one that forgot the field. A malformed component report is a component read error, not a new outcome of a test.

The cost. The request lists components even when this condition needs none of their keys. Addresses remain in runner configuration, so the request alone cannot prove that a reader used the right one.

Example: a launch of `payout-is-sent-at-once` sends these additional request fields:

```json
{ "condition": { "payouts.instant": "true" },
  "components": [ { "name": "api", "report": "/internal/azimuth" },
                  { "name": "website", "report": "/internal/azimuth" } ] }
```

Its report's `components` carries the `start` and `stop` reads under each name. An adapter that predates these fields can still prove a launch with `{}` as its condition.

An adapter is then a few lines in any language. Azimuth's own tests use a small script as an adapter, so testing the core needs no test framework of another stack.

The cost. This is the most public promise of the first increment, and it is made after one adapter. Added fields keep the contract numbers; removing a field or changing its meaning needs a new number and an update of every adapter.

Example: a run of one Check. The test name is invented.

```json
{ "format": "adapter-request-1", "verb": "run",
  "suite": "tests/Api.Tests", "marker_key": "Check",
  "checks": ["another-service-is-refused"] }
```

```json
{ "format": "adapter-report-1",
  "adapter": { "name": "azimuth-xunit", "version": "0.2.0-alpha.1" },
  "build": "ok",
  "tests": [
    { "name": "CallerAccessTests.Refuses_another_service",
      "checks": ["another-service-is-refused"],
      "outcome": "passed", "duration_ms": 412 }
  ] }
```

**An adapter is installed and pinned by its stack's own package manager. The core never downloads one.**

| Stack | Installed as | Pinned in |
| --- | --- | --- |
| .NET | a local dotnet tool | `.config/dotnet-tools.json` |
| Jest, Playwright | a development dependency | `package.json` and its lock file |
| Commands | built into the CLI | the CLI's version |

The project file names the command of each suite's adapter. The core starts that command and reads its report. The pin is a file of the repository, so it is already an input: an adapter upgrade makes the Checks owed. The adapter reports its version, which is stored with each result. A test project still references nothing, because a tool sits beside the code.

A missing adapter is a named state. `azimuth run` says which command is missing and how to install it, and `azimuth init` prints the same line for each stack it found.

**A graph builder is installed and pinned like an adapter.** The .NET builder is the dotnet tool `Azimuth.Graph.DotNet` with the command `azimuth-graph-dotnet`, pinned in `.config/dotnet-tools.json`. The TypeScript builder is the npm package `@azimuth-sh/graph-typescript`, a development dependency. Its command is `npx --no @azimuth-sh/graph-typescript`. The Rust builder is the binary `azimuth-graph-rust`, which comes with the CLI, as `azimuth-cargo` does, and the core finds it first in its own version's folder. It reads the code through `rust-analyzer scip` of the repository's own toolchain. So a repository pins rust-analyzer by listing `"rust-analyzer"` and `"rust-src"` in the `components` of `rust-toolchain.toml`, and that file is a source of the builder's report. The builder reports its own version and the version of rust-analyzer, and it refuses a rust-analyzer outside the range it was tested with, naming the version and the range. The `[builder]` table of a structure profile names the command, as `adapter` does for a suite. A missing builder is a named state: the command says which program is missing and how to install it. Example: the profile of the area `api` of `payouts` holds `command = "dotnet azimuth-graph-dotnet"` under `[builder]`.

**`not started` means that the program on the command line could not be started.** An adapter that is started through a host program, such as `dotnet azimuth-xunit`, cannot be told from a crashed one when it is missing: the host starts, ends with a failure and prints a text, and reading that text would be a guess. Such a launch is `crashed`. The host's own message goes to standard error and names the fix.

The cost. An agent that reads only `run-1` cannot tell a missing adapter from a broken one. It reads standard error, or it runs the restore command of the stack.

Not built: a first question that the core sends to an adapter before a launch, so that no answer means `not started`. It was open for the second increment and was left out there, because it needs a new verb in the contract and one more start of the adapter for each launch. It is not in the accepted list of increment 3, which adds report fields and keeps the contract numbers.

Example: a developer clones `payouts` on a new machine and runs `azimuth run` before `dotnet tool restore`. The .NET suite shows `crashed`, its Checks are owed with `no result`, and dotnet's own message says which command to run.

**The CLI carries a small table of the runners it knows.** That is how `azimuth init` sees a stack whose adapter is absent.

| For each known runner | Example for xUnit | Used for |
| --- | --- | --- |
| How to recognize it in a tree | a project file that references xUnit | knowing that the stack exists |
| The marker form | `[Trait("Check", "<id>")]` | lint |
| The adapter's command and its install line | a local dotnet tool and the line that installs it | the message about a missing adapter |

| For `cargo test` | Rule |
| --- | --- |
| How to recognize it in a tree | a `Cargo.toml` with a `[package]` that has a `tests/` folder or a `#[cfg(test)]` module |
| The marker form | `/// Check: <id>` |
| The adapter's command and its install line | `azimuth-cargo`, and the CLI's own install line, because one script installs both |

Init knows nothing else about a stack.

**`azimuth init` lists suites only for a stack whose adapter is installed.** For another stack it prints the install line and says that this stack's suites are not in the project file. They are added by hand, which is an edit of the project file and so class D. Init never guesses a suite from the names of files.

**`azimuth init` takes the target from the remote's default branch and the repository's name from the remote's address.** The name is the last part of the address, without `.git`. With no remote it takes the current branch, and on a detached head it ends with status 2. With no remote the name is the one of the root folder. The name goes into `repository.toml` and, in the model repository, into the project file. Both are a first proposal in files that a person reads before the first commit.

The folder is the wrong source where a remote exists. A git worktree and a clone into a folder of another name are the same repository, and the name on the host is the one thing all of them agree on. On the server rung the name tells the repositories of a project apart, so a wrong first proposal that is committed is a wrong identity.

The cost. Init lists every test project the adapter finds, also ones nobody will mark. Example: a repository has nine test projects, and five of them sit in a folder of prototypes. All nine become suites. They do nothing without a marked test, but every file in their folders is class C.

Adapters are not bundled in the CLI. The .NET adapter must load the test assembly to list tests and their traits, so it is .NET code, and a team in another language would carry it for nothing.

The cost. Starting takes two installs for a stack, and Azimuth publishes to several registries.

Example: `payouts` already pins one tool in `.config/dotnet-tools.json`. The .NET adapter is a second entry there, and CI runs `dotnet tool restore` before `azimuth run`.

**The .NET adapter is the package `Azimuth.Xunit`, and its command is `azimuth-xunit`.** The tool manifest lists the package, and the project file says `dotnet azimuth-xunit`. The id follows the family of Azimuth's packages on nuget.org, so that a reserved prefix `Azimuth.` can cover it. Its code is in `adapters/xunit/` of the Azimuth repository. Azimuth's own tests pack it into a local folder feed and write the sample's tool manifest themselves, so they need no registry.

**The Playwright adapter is the npm package `@azimuth-sh/playwright`, and the project file says `npx --no @azimuth-sh/playwright`.** The package is a development dependency of the application whose tests it runs, and it has one command. The scope belongs to the project, so nobody else can publish a package under it. The command line names the package and not the bare command, because a bare name is looked up in the registry, where anybody can own it. `--no` keeps `npx` from downloading a package, so a missing adapter ends with a message of `npx`: it may ask the registry about the name, and it downloads and runs nothing. Its code is in `adapters/playwright/` of the Azimuth repository. Azimuth's own tests pack it into a file and install it from that file, so they need no registry.

**The adapter for `cargo test` is the binary `azimuth-cargo`, and the project file says `azimuth-cargo`.** The core finds a command of that name first in its own version's folder, so that a copy of another version on the `PATH` is never taken. `azimuth-cargo --version` prints the version and nothing else. Its code is in `adapters/cargo/` of the Azimuth repository, a crate of the workspace marked as not for publishing, and its Linux binary is linked statically as the CLI's is.

**The Playwright adapter refuses to run from outside the application's installation.** `npx` also runs a copy that it kept in its own cache on the machine, after somebody once started the package without `--no`. Such a copy can have any version, while the pin in `package.json` is the input of the Checks. So the adapter looks at where its own code is. It runs only from a `node_modules` folder of the folder named in the request, or of a folder above it. Otherwise it ends with a failure and says that the package is not installed in this application, and the launch is `crashed`.

A link counts by where it stands. pnpm keeps every package in a store and puts a link into `node_modules`, and a link there that leads to the adapter's code is the application's installation.

**The adapter names the versions of Playwright it works with.** Its package states them. With another version the adapter ends with a failure that says so, and the launch is `crashed`.

The reason is how the adapter reads the resolved config. It uses a file of Playwright that Playwright does not document, because the documented way leaves out the entries of a config that starts several servers. A version that nobody ran the tests against could read a config wrongly, and then a suite would run against a server that the adapter should have refused.

**Keeping the range current is recurring work.** Playwright brings out a new minor version about once a month, and the adapter refuses a version above its range. So an application that moves to a new Playwright waits for a release of Azimuth. Whoever maintains Azimuth does this for each new minor version:

| Step | What is done |
| --- | --- |
| 1 | the version of Playwright in the lock file of Azimuth's own tests is raised to the new one |
| 2 | the tests with the real runner are run at both ends of the range. They pass, or the adapter is repaired first |
| 3 | the upper end of the range in the adapter's package and in its readme is raised, in a change of its own |
| 4 | Azimuth is released, and an application raises Azimuth and Playwright together |

The lower end moves only when an old version stops passing or costs too much to keep. The release that drops it says so.

The cost. It is about one release a month that nothing else asked for, and an application cannot take a new Playwright on the day it appears. Skipping the work does not break anything silently: the adapter refuses and names the version and the range.

Unmeasured: how often a new minor version really breaks the adapter, and so whether a version above the range could run with a warning instead.

For Playwright the install line is `npm install --save-dev --save-exact @azimuth-sh/playwright@<version>`. `--save-exact` writes the one version into `package.json`, as the tool manifest of .NET holds one version.

The cost. A scoped name is longer to type, and the line in the project file is longer than the one for .NET. A new package under the scope is published by a person the first time, because the registry binds trusted publishing to a package that exists.

**A package says where it comes from.** A published version cannot be changed, so each adapter package names its license, the project's site and the source repository, and carries a short readme. For `Azimuth.Xunit` that is the license `Apache-2.0`, the site `https://azimuth.sh`, the repository `https://github.com/azimuth-sh/azimuth` and the author `Azimuth`. The readme says what the adapter is, how a repository installs it and how a test is marked.

**The line that installs an adapter names the version of the CLI that prints it.** The CLI and its adapters are released together under one version, so the CLI knows which adapter belongs to it. For xUnit the line is `dotnet tool install --local --create-manifest-if-needed Azimuth.Xunit --version <version>`. Without a version `dotnet` skips a pre-release, so the printed line could not install an alpha. The readme in the package shows the line with `<version>` and says that `azimuth init` prints it filled in. `azimuth init` prints the line on a line of its own, so that it can be copied whole.

The cost. The printed line ties the adapter to the CLI's version. A team that wants another adapter version edits the tool manifest by hand, and the core compares the two versions with nothing.

**The .NET adapter lists tests by reading the built assembly, and it runs nothing to do so.** A test is a method with `[Fact]`, `[Theory]` or an attribute that derives from them. It runs the asked tests through `dotnet test` with a filter on the marker, and it reads the outcomes from the runner's result file. It uses no package beyond the .NET runtime.

The cost. The adapter decides by itself what a test is, so in a rare case it can disagree with xUnit. The launch is the guard: it gives no result when the tests run differ from the tests listed.

Example: three API tests of `payouts` carry `[RealWebsiteFact]`, an attribute of their own that derives from `[Fact]`. The adapter follows the base types and lists them as tests.

Open: whether nuget.org reserves the prefix `Azimuth.` for the project. A person asks for it.

**A stack does not need every contract.** An adapter alone is enough to start without a condition. A Check with a condition also needs component reports from a context library or an implementation of that contract.

| Support | What you get |
| --- | --- |
| Adapter only | Checks with no condition work. Every file of the repository is an input, so results are rarely kept |
| Plus a build closure provider | Results are kept when a change is outside the suite's build |
| Plus a reference graph and a structure profile | Precision per unit |
| Plus a step library | Controls and three outcomes. Without it a test has only pass and fail |
| Plus reports of components | Checks under a condition, with the values and sources actually read |

**Missing stack support never makes a result count with weaker proof.** A new stack starts coarse and right. A missing context report leaves a conditioned Check owed.

**Two rules keep the cost per stack low.**

- **Use what the stack already has.** The runner's own tags and filters, the build tool's own graph, existing architecture test tools. An implementation is a thin wrapper with a common report.
- **Many kinds are path templates.** "A slice is a file `{Domain}/{Name}.cs`" needs no parser. A generic template resolver covers most kinds in any language.

Example: the payouts product has three stacks in one project.

| Area | Adapter | Marker form | Input provider | Structure |
| --- | --- | --- | --- | --- |
| `api` | xUnit | An attribute on a test | MSBuild project graph, then a reference graph | Vertical slice |
| `website` | Jest, Playwright | The runner's own tags | The package and import graph | None yet |
| `deployment` | conftest | A comment line in the policy file | The chart folder and values files | None yet |

### Several graph builders

**Each code tree has one structure profile and one graph builder.** A project with several code trees has several graph builders, and links join their graphs. Example: the payouts product has a .NET graph builder for `api` and `worker`, and a TypeScript graph builder for `website`. A link joins a page of `website` to the slice of `api` whose route it calls.

**A TypeScript library area has no `app`.** The TypeScript graph builder requires `app` only in an area of a component. In a library area it finds no pages and no route handlers, and `app` there is a reading error. Example: the area `ui` mounts `packages/ui`, a package of React components that `website` imports. Its structure profile names the TypeScript graph builder under `[builder]` and has no `app`.

**The TypeScript graph builder reads the routes of a Next.js `app` folder as Next.js resolves them.** Example: `website/app/(admin)/payouts/[id]/page.tsx` offers `GET /payouts/{id}`, because a folder in parentheses adds no segment and `[id]` is a parameter.

**A rule id stands in one file.** The same rule id in two files is refused. A concern file that several structure profiles include counts once, so its rules keep their ids. Example: `api.toml` and `worker.toml` both include `validation.toml`, and its rule ids are no reading error. A rule runs only against the document of its own builder. Example: a rule of the .NET profile about slices never reads what the TypeScript builder reports.

Alpha.14 builds the .NET, Rust and TypeScript graph builders, in that order.

### Teams write their own stack support

**A team may implement the stack contracts itself and publish them later.** This is the normal way a stack gets support.

|  | Local | Published |
| --- | --- | --- |
| Where it lives | A folder in the team's repository | A package in a registry |
| How the project names it | By path | By name and digest |
| How a change to it is seen | Its files are hashed like any other input | The digest changes |
| Effect of a change | Results that used it become owed | The same |

Publishing is packing the same folder. There is no second format.

Example: the payouts team writes the vertical slice structure for ASP.NET Core in its own repository. A slice is a file `{Domain}/{Name}.cs`. An EF configuration is a shared unit of its own that is reached with its entity. Later the team publishes the package and another project pins it by digest.

**What a team cannot replace.** The core rules: how a fingerprint is computed, the Check rule, the launch steps, and the server deciding whether a result applies.

**These implementations are part of what is trusted.** The core cannot prove a team's adapter correct. Two guards apply.

- **A conformance kit per contract.** Small fixture projects with known answers, such as a test that must fail and a marker that must be listed. An implementation that fails the kit cannot produce verified results.
- **Every result records the name and digest of each implementation that produced it.** A bad implementation found later shows exactly which results to distrust.

**The conformance kit of the adapter contract proves the look before the start.** Its fixture suite's runner configuration names an address where the kit listens before the launch.

**The conformance kit for the report of a component calls its callback through a fixture of the stack.** It proves explicit mappings for read and apply, applying possible and not possible, an absent value, an unstated key keeping its source, a later overriding source, and a changed value read again. It checks the component name and the report format, then exercises the same document through the fixture's declared path. A team's custom source runs these cases too. The library and source code are inputs through the product's pinned dependencies; the adapter collects the reports and does not make the library a command.

The cost. Conformance proves the fixture, not that the product reads the setting its mapping names.

**A mapping that names a setting the code does not read is caught by a failed Check when the key's values each have a Scenario.** The launch under the other value applies it to the mapped setting, and the code does not see it. A key whose Scenarios all hold one value is not proven to reach the code.

Example: a fixture maps `payouts.instant`, applies `true`, then adds a source that gives `false`. The report must give `false` from that named source with precedence `after azimuth`.

**The input provider is the dangerous one.** A lying adapter is caught by controls. A provider that narrows too much is silent, because it only keeps a result that should be owed. Its guards are the roles it declares and the referee.

Later: a project lists which implementations it accepts. Later: a trial mode where a new input provider only reports what it would have kept, and the referee measures whether it was right.

Unverified: how each runner lists its tests together with their tags.

## Reviews and what people see

Full evidence is quiet. Anything less is named, per Requirement.

### One review for each Requirement

**A Requirement has one review, with a code part and a Checks part.** The code part judges the code. The Checks part judges whether the Checks, their controls and their Challenges are adequate for the Requirement. The review is stale as a whole when anything it watches changes, see When a review is current. Example: an edit of a marked test file of `payout-is-approved-only-by-finance` makes the whole review stale, and not only its Checks part.

Two more things can happen to a review that do not make it stale.

| What happened after the review | Effect |
| --- | --- |
| Apparatus without `measuring = true` changed | A note next to the review |
| A Challenge reported a finding | The review waits for a disposition |

Example: for the suite that checks the open ports, `Harnesses/Ports*.cs`, `Deployment/PortExpectations.cs` and `Common/Probes/` are apparatus with `measuring = true`.

### States of one Check

| State | Shown with |
| --- | --- |
| Passed, run now | Where: this machine or the reference environment |
| Passed, kept | Who produced it, at which commit, how long ago |
| Failed | The failing tests |
| Owed | The reason |

**A result names a commit only as far as that commit was the code.** A local run may see paths that are edited, new or deleted, and the record holds them as `edits`. The text then says `commit b8f6d2a with uncommitted edits`, and `edited_paths` in `check-1` is their number. For a run on exactly the commit the number is 0, and the text names the commit alone. The text does not list the paths. The record does.

**Reasons for owed:** an input changed, never run, deferred by the lane, cannot run here, failed on these inputs, inconclusive, contradicted, the start-up guard is owed, expired, no result, context not applied, runs in CI.

**"An input changed" names the part,** using the part digests stored with the result.

### Marks that weaken a pass

They are shown next to the pass and never hidden.

- Unstable, from the server.
- Local result only, with no reference result yet.
- The review is stale, or apparatus changed since the review.
- A Scenario has no Check at all.
- Bounds, assumptions or a sampled input range that an adapter reports for a test, such as a proof bounded to ten loop turns.
- The Checks are not challenged for the current code.

**The mark "local result only" exists only when the project names a server.** Without one, every result is local, and a mark on everything is a mark on nothing. The quiet line of status then says where the evidence is from.

| The project file | A pass with no reference result | The quiet line |
| --- | --- | --- |
| Names no server | no mark | "1 Requirement, proven on this machine" |
| Names a server | marked "local result only" | "1 Requirement, proven" only when reference results exist |

The cost. Two people can read different status for one commit, because each machine computes status from what it holds. The shared signal on the core rung is the CI job.

### Challenge states on a Requirement

| State | Shown as |
| --- | --- |
| Clean for the current fingerprint | Nothing |
| Owed | "Checks not challenged for the current code" |
| Findings | Each finding with its disposition, or "awaiting disposition" |
| Inconclusive | Named as a gap |

### Not assessed

**A Requirement is not assessed when no Check and no review is required of it and none of its Scenarios has a Check.** Status shows it as neutral: it is neither proven nor incomplete, and the quiet line counts it apart. Example: a team writes the Requirement `payout-is-sent-at-once` and its Scenarios, declares nothing and writes no Check. Status shows it as not assessed.

### The page per Requirement

```
Requirement api-enforces-the-callers-role
  Evidence for this tree: incomplete
    every-endpoint-states-its-role   owed: cannot run here (docker)
    the-role-comes-from-the-website  passed, kept (CI)   unstable: 17 of 20
  review: current, apparatus changed since the review
```

The Check ids and the states are invented for the example.

### Where each page comes from

| Page | Source |
| --- | --- |
| The plan and one Check's state | The local cache, offline |
| Stability and history | The server. When it is unreachable, the page says so |
| Challenge states and review states | The server |
| Status of a deployment | The server |

## Changes and git

**The model is edited in place on the change branch.** There are no delta files. Merging the branch applies the change. The model on `main` is always the accepted account.

**Nothing in Azimuth points at a commit as identity.** A result points at a fingerprint. A review or an approval points at the content it covered. A commit SHA is information only.

**Any git workflow works.** A merge commit, a squash, a rebase, an amend, Gerrit and stacked diffs are all allowed, because no record is orphaned when history is rewritten.

| A delta gave | Replacement |
| --- | --- |
| A diff of the change in terms of Requirements | A computed diff between two commits: added, changed and removed Requirements and Scenarios. It is never stored |
| A guard against a baseline that moved | Digests. After `main` is merged in, a Requirement that changed has owed reviews by itself |
| Detection of two changes editing one block | The same digests. A CI rule on block claims is an early warning only |
| A record of what was approved | An approval record in the server, keyed by the content it covered |

**Kept from the conclusions of 9 November.**

- Small finished changes. Big work is a chain of changes that come from one initiative.
- One branch per change.
- The proposal is a historical document and is not edited after approval.
- Expectations are taken from intent and never from the code.

**Records leave and enter a server only as an export.** Records live in the server and never in the tree. One mechanism serves a lost server, a move between regions, a move between hosted and self-hosted in either direction, and an audit years later.

| Rule | Why |
| --- | --- |
| One export format per project: every record as stored, with the content digests it is keyed by, signed by the exporting server | one mechanism for every case |
| An organization can export by itself at any time, also on a schedule to its own storage | no lock-in on the hosted server, and no dependence on the operator for a backup |
| Imported records keep their origin: "imported from" plus the name of the server | a person's decision was proven by a login on another server, and the new one cannot check it |
| Imported records count only after the project owner accepts that origin once, on a page | it is one decision of one person, like the baseline at adoption |
| Grants and credentials never travel. They arrive as history | a grant is trust in runner classes registered on that one server |
| The measurement part of work records is a separate export | it has its own access, and a team may move the evidence without the cost data |
| Status never reads an export from the tree | a file in the repository can be edited by the change it judges |

**The cost.** An export holds personal data: who approved, who wrote which file. It leaves the server's access control the moment it is written, so where it is stored is the team's responsibility.

Example: a team starts on a server of its own and later moves to the hosted one. Its owner exports from the first and imports into the second. Every Requirement keeps its status, because the content digests are the same. The pages say "imported from" the old server, and the owner accepts that origin once. The grant for the area `billing` does not arrive as active. The runner class is registered again and the grant is given again, with the old cases visible as evidence.

Later: a signed archive per merged change inside `changes/finished/`. It makes the repository grow, and it publishes names in a public repository.

Open: how the order "expectations before code" is proven. Reading it from commit order is the last use of a commit as identity, and a rebase destroys it.

## Realization and the plan

`realization.md` says where a Requirement is realized and which choices the code must keep. The implementation plan says what will be done in one change.

### Roots

**A root marks where the realization of a Requirement starts.** Roots are declared per Requirement in `realization.md`, or in the shared part of a mechanism. They are few and coarse.

**Only `Unit:` and `Kind:` lines are roots for owned code.** `Link:` and `Resource:` lines name what the Requirement's code relies on across components and outside the code. The reviewer reads them, lint checks that they name real links and resources, and they pull no code into the review.

| Form of a root | Example |
| --- | --- |
| A `Unit:` line that names a structure unit | `Unit: slice Payouts/ApprovePayout, in api` |
| A `Kind:` line that names every unit of a structure kind, derived from code. New units enter by themselves | `Kind: endpoint, in api` |
| A `Unit:` line of the kind `file` or `folder`, which the core knows in every area | `Unit: folder src/Approvals, in website` |

Example: in a project whose areas have no structure profile, an entry reads:

```
### Requirement: payout-is-approved-only-by-finance
Unit: file src/Auth/ApprovalPolicy.cs, in api
Unit: file src/Payouts/ApprovePayout.cs, in api
Unit: folder src/Approvals, in website
```

**A `Kind:` line names every unit of the kind, now and later.** Each of them is a root, so a new unit of the kind joins the owned code and makes the review stale. A `Kind:` line on a kind with many units makes the review stale often; a `Unit:` line, or a structure rule that keeps a choice true, is then the better tool. Example: with `Kind: endpoint, in api`, an agent adds the endpoint that refunds a payout, and the review goes stale.

**A Requirement realized in several components names roots in each of them.** A root belongs to every Requirement that names it, so an edit of a slice that two Requirements name makes both reviews stale. Lint reports a Requirement that names roots and whose Checks' tests enter a component where it names none. A test enters the component its own needs name: an API test enters `api`, a browser test enters `website`. A test with no needs enters the component of the units it references directly. A component that the tests reach only further along, through a page's call, is not reported: the author and the reviewer decide whether it realizes the Requirement or only serves it data. Example: the browser tests of `payout-is-approved-only-by-finance` open the approval page of `website`, so lint reports an entry of that Requirement that names roots only in `api`.

**A root in a library area counts as a root in each component that reaches it.** A test of a suite of a library area that has no needs enters no component. A test with needs enters the component that its needs name, as any test does. Example: the entry of `payout-dates-skip-holidays` names only `Unit: domain-type PayoutCalendar, in domain`, and its Checks' tests call `api`, so they enter `api`. `api` reaches `PayoutCalendar`, so lint reports nothing. The tests of `domain-tests`, a suite of the area `domain`, call no component, so they enter none.

- **Roots may sit in different areas.** Each is resolved by the structure profile of its own area.
- **A name that matches nothing is a lint finding.**
- **A long list of `Unit:` lines may become a `Kind:` line,** at the cost that every new unit of the kind makes the review stale.
- **A Challenge selects roots.** It loses method precision. Named parts of a file can bring that back later.
- **A reverse lookup is derived:** for a slice, the Requirements that name it.

Example: all of `payouts` would need, for example, 100 root lines for 40 Requirements, and 30 of the 40 need one or two.

**Where an area has no structure profile, a root may only be a file or a folder.** A `Unit:` line there that names a unit of a structure profile's kind, or a `Kind:` line, is a lint finding of its own: "this line names a kind, and the area has no structure profile. Use a `file` or `folder` unit." It is not reported as a name that matches nothing, which would send the author looking for a typo.

**In an area that a structure profile reads, a `file` or `folder` unit is a finding of lint, unless no kind of the structure profile claims that file.** The finding names the unit to write instead. Example: `Unit: file src/Payouts/ApprovePayout.cs, in api` is a finding, and lint says to write `slice Payouts/ApprovePayout, in api`.

The first increment of the core has no structure units. A unit built there would have no reader: no enforcer exists, the planner does not narrow, and reviews arrive later. The cost is that a file list cannot say "also future ones", so a Requirement whose root must be a kind waits for a structure profile.

**A root is a name. The structure profile resolves it to source files.** The resolved files are derived each time and are never stored in the account.

- **A unit may be several files.** Example: the unit `folder src/Approvals` is every file of that folder.
- **A unit smaller than a file resolves to the whole file.**

Example: `api-keys-are-never-disclosed` has five roots: four entities and the file `Partners/ApiKeyOperations.cs`.

**An EF configuration is not a part of its entity's unit.** A .NET structure profile may make it a shared unit of its own that is reached with its entity, see Code that nothing references. Owned code stops at it, as at any shared unit. Example: a root names the entity `Payout`, and `PayoutConfiguration` joins the review only through a `Unit:` line of its own.

### Owned code

**Owned code starts from every unit a root names, except global units.** It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it.

Example: an entry reads `Unit: slice Payouts/ApprovePayout, in api`. The slice references the approval policy, and the policy references the money type. The slice is named, so it is owned. The approval policy is private, so it joins, and it joins the owned code of every Requirement whose roots reach it. The money type is shared, so it stays outside, and owned code takes nothing further through it.

Example: `ApprovePayout` calls `IPayoutStore.Approve`, and `PgPayoutStore` implements it. Both are private, so both join the owned code. An agent that moves a check of the approval into `PgPayoutStore` makes the review stale.

**Owned code follows a reference into a library area as into any other area.** A library area belongs to no component, and a reference into it is no link. Example: `ApprovePayout` calls `PayoutCalendar.NextBusinessDay`, a private unit of `domain`. `PayoutCalendar` joins the owned code, so an edit of it makes the review stale.

**A reference from one operation to another does not bring the other operation into the review.** Such a reference breaks the core rule and is reported by structure lint. Example: `ApprovePayout` uses a response type that `Payouts/GetPayout.cs` declares, and that file stays outside the review of a Requirement whose roots name only `ApprovePayout`.

**A setup group joins when its setup registers an owned unit or lists an owned unit as a start task.** Example: `PayoutsSetup` lists the loading of payout limits as a start task, so it joins a review whose roots name the limits loader. A setup group whose start task only calls owned code does not join: a start task of the approvals setup calls the limits loader, and that setup stays out. Planning keeps the wider rule: a setup is an input of the Checks whose code part holds a unit that it or its start tasks use directly, other than global units.

**Shared code is watched by its own Requirement, through the roots of that Requirement, or by a `Unit:` line of a Requirement that cares about it.** A Requirement that uses a mechanism names it with `Mechanism:`, and its review stays current when the mechanism's code changes. `azimuth status` lists the units of shared code that no review watches. Example: no Requirement names the money type, so status lists it.

**Shared code that keeps a promise gets a mechanism's Requirement.** A helper with no behavior worth stating may stay unwatched, guarded by its Checks. Example: the cache of payout limits promises that a changed limit is used within a minute, so it belongs to the mechanism `limit-cache`.

### When a review is current

**A review is current while what it watches is unchanged.** Otherwise it is stale.

| Part | Changes when |
| --- | --- |
| The Requirement and its Scenarios, as raw text | Their text changes |
| Its entry in `realization.md`, as raw text | A line or a choice of the entry changes |
| The shared part of its file and of the capabilities or mechanisms above it | A choice or another line in it changes |
| Its owned code | A unit of the owned code changes, or a unit joins or leaves it |
| The mechanisms that its `Mechanism:` lines name | A Requirement or Scenario of such a mechanism changes |
| The units that its `Resource:` lines find | A unit starts or stops defining or using the resource |
| Its searches | The result of a search changes |
| The marked test files of its Checks | A marked test file changes |
| The apparatus with `measuring = true` that the tests of its Checks reach | Such apparatus changes |
| Its section of `verification.md`: its Checks with their claims, suites and `Reuse:`, and its `Focus:` | Their text changes |
| For a use of a pattern, the Scenarios and claims that the use takes from the pattern | Their text changes |

**Any edit to a file a review watches makes the review stale, whatever its Checks say.** A Check that fails while no watched file changed leaves the review current. Status shows a stale review whose Checks fail apart from a stale review whose Checks pass, because the first needs a fix before a reviewer reads it. A fix that touches only unwatched files raises a question about the review's searches. Example: a Check of the approval fails, no watched file changed, and the fix is in the money type. The person asks whether a search of the entry should have watched it.

**A changed choice makes stale the review of every Requirement it applies to,** because that review asks whether the code follows each choice. Example: a choice in the shared part of `payouts/realization.md` changes, and every review under `payouts/` goes stale.

**The review watches the raw content of its model sections.** An Azimuth upgrade that rewrites model files makes reviews stale once. Example: an upgrade rewrites how a `Unit:` line is written, and each rewritten entry is reviewed once more.

**Validity follows content.** The review stores a digest per part. Equal digests mean the review is current, on any branch and after any revert. A stale review names the part that changed, and the next round reads what changed, see The review loop.

**Reads never affect validity.** What a review watches does not depend on which files its reviewer opened. With a structure profile, owned code and measuring apparatus are computed, and leaving code out is justified only by enforced rules. Without a structure profile, a review watches path patterns and text searches, and status marks cross-cutting reviews as weak. A review is cross-cutting when its entry has a `Search: text` or `Search: lines` line and no structure profile reads the areas it watches. Example: in a payouts project with no structure profile, the reviewer of `payout-is-approved-only-by-finance` opens the money type to understand the slice, and a later edit of it keeps the review current.

**Checks guard behaviour. The review guards a judgment.** A fingerprint already covers every file a test depends on. The review says that this is the right place, that the choices were followed and that the Checks are adequate. It does not watch the whole closure a second time.

|  | Owned code | Roots plus everything they reference |
| --- | --- | --- |
| Review goes stale when | A unit of the owned code changes | Any file in the closure changes |
| Effect of a shared file | None | `Common/Errors.cs` makes, for example, 200 slice files stale at once |
| Risk | A change outside what the review watches is not seen by it | People approve stale reviews without reading |

Example: an edit of the approval policy makes the review of `payout-is-approved-only-by-finance` stale, and the reviewer reads the policy again. An edit of the money type keeps the review current, and the Checks that depend on the money type become owed.

**The cost.** `Program.cs` of `api` adds the middleware that reads who sent each request. If that line is deleted, the middleware's own file is unchanged. No review sees it unless a search of its entry watches the line. Without such a search, only a Check catches it.

### Roots and Checks

**When Checks exist, they are a cross-check, not the basis.**

| Disagreement | Finding |
| --- | --- |
| A root that no Check of the Requirement depends on | The Checks never run the code said to realize it |
| An operation the Checks depend on that is not a root | A root is probably missing |

**The operations that a Requirement's Checks depend on are those whose offers the tests' own needs meet, and those that the tests reference directly.** An operation that only apparatus reaches is not counted. Example: a test of `payout-above-the-limit-is-refused` sends `POST /api/payouts`, which the slice `Payouts/CreatePayout` offers, so its Checks depend on that slice. A seeding helper of the tests calls `Payouts/ApprovePayout`, and that slice does not count, because only apparatus reaches it.

**A root counts as depended on when it is anywhere in the code part of a Check of the Requirement.** A `Kind:` root counts when any unit of its kind is there. Example: `Kind: endpoint, in api` counts when the code part of a Check of the Requirement holds any endpoint of `api`.

**Without Checks a missing root has no mechanical guard.** The reviewer judges whether the roots are complete, and the Requirement's page says that its evidence is a review only.

### What the reviewer judges

**The code part of a review always asks four questions.** Are the roots complete? Does the code follow each choice? Does the code do anything the Requirement does not ask for? Does the code do what each Scenario says? The fourth is asked whether or not the Scenarios have Checks, because a Check can be weak.

| Question | Why a Check cannot answer it |
| --- | --- |
| Are the roots complete? | A Check reads the places it knows. It cannot know a place nobody named |
| Does the code follow each choice? | A choice is about how. A test sees only what |
| Does the code do anything the Requirement does not ask for? | A test shows what happens when asked. It does not show what else is there |
| Does the code do what each Scenario says? | A Check can be weak |

**The Checks part asks whether the Checks, their controls and their Challenges are adequate for the Requirement.** A `Focus:` line adds a question and never replaces these.

**A review may read anything it needs.** A review never makes a Requirement proven on its own.

Example: `payout-is-approved-only-by-finance` has a Scenario in which a support agent's approval is refused. Its Check sends that approval and sees the refusal. The reviewer answers what that Check cannot.

- **Roots complete?** Is there a second path that approves a payout, such as an import?
- **Choice followed?** If the choice is "the approval policy decides every approval", the reviewer confirms that no slice checks the role by itself.
- **Anything extra?** Does the slice that approves a payout also change its amount?
- **Scenario met?** Does the policy refuse every role but finance, and not only the support agent that the Check uses?

### What a review records

| Field | Content |
| --- | --- |
| Outcome | Accepted, or issues |
| Reviewer | Who reviewed |
| Digests | The parts the review covered |
| Files read | The digest of every file the round read |
| Commit | The commit the round was made on, as information only |
| Focus | The answer to each question that a `Focus:` line adds |
| Additions | The roots and searches that the reviewer added to the entry |
| Issues | Each names a question and a place. Each is fixed by a new increment |

**A record holds one round of one reviewer.** A round records the digest of every file it read. "Changed since the round before" compares those digests with the files as they are now. A round may also record the commit it was made on, as information only.

**Review acts are records, written to the outbox and moved into the store by `azimuth sync`, like results.** A round is a record of the format `review-1`. A withdrawn issue is a `withdrawal-1`, and a reopened review is a `reopen-1`; each holds its reason. Until the server rung, `actor` is `this machine`, and the reviewer's name stands in the body. Example: the reviewer of `payout-is-approved-only-by-finance` records a round with one issue, and the outbox gets one `review-1` record whose issue 1 names `ApprovePayout.cs`.

**Until work records exist, the independence rule is not checked.** The core records the reviewer's name as the reviewer gives it, and status says so. Example: an agent that wrote `ApprovePayout.cs` records a round on it, and its entry shows `independence: not checked`.

**A round may be recorded only when nothing it watches has an uncommitted change: no file in an area that it watches, and no model file that holds a section it watches.** An edit, a deletion and a new file that git does not ignore all count, also in a file that the review itself does not watch. Example: a reviewer finishes a round while `ApprovePayout.cs` still has an uncommitted edit. The round is recorded after the edit is committed. Example: an uncommitted edit removes the marker of a test in `tests/Api.Tests`, so the review would stop watching that test. The round still waits for the commit, because the file lies in an area that the review watches.

The cost. An uncommitted edit of an unrelated file in a watched area also stops the round, until it is committed or set aside.

**Every round answers every `Focus:` question.** `azimuth review record` refuses a round whose input leaves a `Focus:` question of the Requirement without an answer. It ends with status 2 and names each missing question. Example: `payout-is-approved-only-by-finance` has `Focus: can a support agent approve a payout by any other path?`, and a second round whose input holds no answer to it is refused.

**The reviewer may add roots and searches to the entry during the review.** The record holds them as the reviewer's own additions. Removing a root stays with the author. Example: the reviewer finds that the slice `Payouts/ImportPayouts` also approves a payout, and adds `Unit: slice Payouts/ImportPayouts, in api`.

**The reviewer lists each added line in the input of `azimuth review record`, as `{"kind": "addition", "line": "..."}`.** The command refuses a round when a listed line is not in the committed entry. Example: the reviewer lists `Unit: slice Payouts/ImportPayouts, in api`, and the round is recorded only after the entry with that line is committed.

**In an area that a structure profile reads, a reviewer may not add a `Unit:` line naming a `file` or `folder` unit.** The reviewer adds the unit that the structure profile's kind gives instead, or a search. In an area that no structure profile reads, a reviewer may add `file` and `folder` units.

**No free notes.** If the reviewer learned something a later reader needs, it becomes a choice with its reason in `realization.md`.

### Who reviews

**The default reviewer is an agent that did not write the code.** A person approves what is built (the Requirement) and how (the choices in the plan). The reviewer confirms that the code was built that way.

| Reviewer | Rule |
| --- | --- |
| An agent | The default. It runs in a separate session and never sees the author's conversation. It reads the Requirement, the entry, the owned code and the tests of the Checks |
| A person | May always review in place of the agent, or after it |
| A person, required | A Requirement may demand it. Stricter is free, looser needs a review, as with `Reuse:` |

**A Requirement may ask for N reviewers.** Each reviewer runs their own rounds and does not see another reviewer's findings before recording their own round. In the first round, all of them read the same files. The review closes when the last round of every reviewer leaves no open findings. A reviewer with no record starts with everything the review watches. Example: `payout-is-approved-only-by-finance` has `Review: required, 2 reviewers`. The first finds nothing and the second raises an issue, so the review stays open.

**The record says who the reviewer was.** For an agent: its model and effort. For a person: their identity. The Requirement's page shows it.

**The reviewer names itself with `azimuth review record`.** `--reviewer` gives the name, and an agent adds `--model` and `--effort`. A record with a model is an agent's, and one without is a person's. The name tells reviewers apart, because two reviewers of one Requirement may share a model and an effort, and `azimuth review dismiss` matches on it. Example: two agents review `payout-is-approved-only-by-finance` with the same model and effort, as `--reviewer reviewer-1` and `--reviewer reviewer-2`.

**The project decides what is acceptable.** The core records and shows. A project may say "the reviewer must be a different model family than the author" or "security Requirements need a person".

| Claim | Verifiable |
| --- | --- |
| The reviewer's identity differs from the author's | Yes, from the credentials of both |
| The reviewer's model and effort | Yes, from recorded provenance |
| The reviewer did not see the author's reasoning | No. It is a rule of the process |
| The reviewer read the code carefully | No. A Challenge is the only test of that |

**A person who wants to understand a Requirement reads the same three things as the reviewer.** That is why `realization.md` must stay small.

Example: `api-keys-are-never-disclosed` is a Requirement where a project could demand a person, because a missed fifth place for a key is costly.

**An agent reviewer always runs in a fresh session.** It never sees the author's reasoning. It reads the model and the code, not the author's report.

**The same configuration is weak evidence.** When author and reviewer ran on the same configuration (model, effort, guidance), the status says so, the same way it marks a Check and code with one author. It is allowed, because requiring another vendor is impractical with local models.

**A required person is a hard cap.** An agent's review is evidence. A person's review is a cap. No rule about autonomy replaces a person that a Requirement requires. A Requirement carries no criticality level: this declaration is the only cap.

### What `realization.md` holds

**The realization is the current set of choices, links, resources, mechanism lines, searches and code lines. Nothing else.** The history of a choice stays in archived plans, in the `decisions.md` of initiatives and in git. Example: the team stops keeping payout limits in memory and reads them from the database. `realization.md` holds only the choice to read them. The earlier choice stays in the archived plan and in git.

**An entry may hold choices and these lines.** The lines `Unit:` and `Kind:` are the code lines.

| Line | What it names |
| --- | --- |
| `Link: <kind> <address>, <from> to <to>` | a link, see Links |
| `Resource: <kind> <name>, in <area>` | a resource, see Resources |
| `Mechanism: <name>` | a mechanism that the code relies on, see Mechanisms |
| `Search: <search>` | a search whose result the review watches, see Searches |
| `Unit: <kind> <name>, in <area>` | one unit |
| `Kind: <kind>, in <area>` | every unit of a kind |

**A capability's shared part holds only choices.** A mechanism's shared part holds choices and every line of an entry, and its code lines count for every Requirement of the mechanism. Code that several Requirements of a capability share is named in each of their entries, or, when it keeps a promise worth its own evidence, it becomes a mechanism. The name of a unit is unique only inside an area, so each code line names its area.

Example: every Requirement under `payouts/` relies on `src/Auth/ApprovalPolicy.cs`. Either each entry names `Unit: file src/Auth/ApprovalPolicy.cs, in api`, or the team makes a mechanism `approval-policy` and each entry says `Mechanism: approval-policy`.

Example:

```text
### Requirement: payout-above-the-limit-is-refused
Link: route POST /api/payouts, website (server) to api
Resource: table payouts, in payouts-db
Mechanism: limit-cache
Unit: slice Payouts/CreatePayout, in api
```

**The realization holds no domain entities, API contracts or database schemas.** They belong to the plan of a change. Example: the columns of the payouts table stand in the plan, and `realization.md` does not repeat them.

**The rule is the one for code comments: why, never what.** A choice earns its place if a capable agent reading only the intent and the code would get it wrong or undo it.

| Kind of sentence | Home |
| --- | --- |
| A walk through the code | Roots, and the code itself |
| Behavior said again | The Scenario |
| A task for the implementer | The implementation plan |
| A convention: every X does Y | A structure rule with an enforcer, or a Check over every unit |
| A convention that no tool can enforce and that an agent cannot work out | The team's instruction file for agents |
| A decision for the whole project | A choice of the Requirement whose property it secures |
| A choice with its reason | `realization.md` |

A choice is written `- Choice:` followed by what was chosen, with its reason in the lines under it. A choice has no type, no name and no id. A choice changes freely. A decision about how the system is built is a choice too, see below.

Example:

```text
- Choice: a payout is sent from a queue and not inside the request.
  A bank can take minutes to answer, and the request must not wait for it.
```

**A choice may carry `Rejected:` lines.** A line `Rejected: <alternative>, <why>` under a choice names an alternative that the team turned down, and why. A choice may have several, one line each, and none is required. The review guards them as it guards the choice. A `Rejected:` line belongs to the choice above it, so it may stand in a shared part. A `Rejected:` line that is not indented under a choice, or that gives no reason after the alternative, is a lint finding.

Example:

```text
- Choice: a payout is sent from a queue and not inside the request.
  A bank can take minutes to answer, and the request must not wait for it.
  Rejected: a call to the bank inside the request with a long timeout, a slow bank would hold every partner's request.
```

**It is written with the code, once the code works.** It is not written before the code.

Example, with invented numbers: a `realization.md` written without this rule is 40 KB for two Requirements. The estimate under this rule is 2 to 3 KB.

**A decision about how the system is built is a choice in the realization of the Requirement whose property it secures.** That Requirement stands in a capability, or in a mechanism that exists for its own sake. Nobody makes a mechanism only to hold a decision.

**A choice may stand under a Requirement whose review is not required.** Its entry then holds choices and no roots. A choice is unguarded when no Requirement it applies to has a required review. Nothing compares an unguarded choice with the code, so it can drift from the code unnoticed, and the index of reasons marks it unguarded.

Example: `payout-reaches-the-partner` declares no review. Its entry in `realization.md` holds one choice, "a payout is sent from a queue and not inside the request", and no roots. The index of reasons lists that choice as unguarded.

Example: the team decides to keep payouts in PostgreSQL. A unique index there decides between two workers that pick up one payout, so the decision secures `payout-is-never-sent-twice`. The choice stands in that Requirement's entry:

```text
### Requirement: payout-is-never-sent-twice
Resource: table payouts, in payouts-db

- Choice: payouts are kept in PostgreSQL, with a unique index over the payout and its attempt.
  Two workers may pick up one payout, and only the database can decide between them.
  Rejected: a document store, it has no unique index across documents.
```

**A convention with no property of the system is not a choice.** Where a tool can enforce it, it is a structure rule. Where no tool can and an agent cannot work it out, it stands in the team's instruction file for agents. Its history stands in the `decisions.md` of the initiative that settled it. The index of reasons, a built-in view, lists the choices with their reasons and `Rejected:` lines and the structure rules with their `says`. It is the project's index of architecture decisions.

Example: "a slice holds one operation" is a structure rule of `api`, with a `says`. "Name a payout in the partner's words" is a line of the team's instruction file. Neither is a choice, and neither needs a mechanism.

### Links

**A link has a kind, an address, a from end and a to end.** Each end names a component, which a component side may qualify, and links end at components. An outside party may be an end. Example: a route that the server side of `website` calls and `api` offers.

**A link joins a need and an offer of the same kind.** The core knows one link kind now, route. Message comes later, and a structure profile may publish more. An address names the component first and then the address in the kind's own form, such as `api: GET /api/payouts/{id}` for a route. A need meets an offer when the kind, the component and the address are the same. A parameter in the offer's path, such as `{id}`, stands for any one segment of the need's path.

**A `Link:` line names the kind, the address and the two ends:** `Link: route GET /api/payouts/{id}, website (server) to api`. The to end names the component that offers the link, so the address in the line leaves it out. Where Azimuth prints a need or an offer on its own, such as in `azimuth check show`, the address carries the component in front: `api: GET /api/payouts/{id}`.

**A need in a library area gives one `link` row for each component that reaches its unit.** That component is the row's `from_component`, and the side of the unit's kind is its `from_side`. The to end stays as the graph builder gives it. A need whose unit no component reaches gives no `link` row. Example: `PayoutsClient` in `Payouts.Domain` calls `GET /api/payouts/{id}`, and only `worker` reaches `PayoutsClient`. The row names `worker` as its from end, so the line `Link: route GET /api/payouts/{id}, worker to api` matches it.

**Structure lint reports a `link` row of a need in a library area whose `from_component` does not declare its `from_side`.** The finding stands at the need and names the kind and the component. Example: the area `ui` mounts `packages/ui`, and its kind `client-component` declares `side = "browser"`. `website` reaches a `fetch` in such a unit, and it declares the sides `browser` and `server`, so the row gives no finding. A component `admin` that declares no `sides` and reaches the same unit gives a finding that names `client-component` and `admin`.

**A link is written the same way with or without a structure profile.** Lint holds it against the graph where a structure profile reads the area. The review judges it where none does. Example: a team with no structure profile writes the line above, and the reviewer reads both sides of the call.

**No links is a normal state** for a Requirement and for a mechanism.

**A structure profile finds how its stack writes links in code.** It may publish further link kinds, and its kinds publish the component sides. The core knows only what a link holds and its own link kinds. A link that a structure profile cannot match is a finding or is left to the reviewer. Example: a structure profile reads the route that a slice of `api` offers and the call that `website` makes to it.

**A structure profile lists its further link kinds in `link_kinds`.** Needs and offers in `graph-1` carry `kind`, and the core matches every kind by kind, component and address. The names of the core's own kinds, route and later message, are reserved. Where a published kind has no finder, lint leaves a `Link:` line of that kind to the reviewer. Example: the profile of `api` has `link_kinds = ["grpc"]`, and an entry writes `Link: grpc payouts.v1.Payouts/Approve, website (server) to api`.

**A table and a setting are resources and not link kinds.**

### Resources

**A resource is a named thing that exists when the system runs, apart from the code:** a table, a queue, a flag, a setting, a content folder, a cluster object, a metric, an alert or an objective. Units are what people write; a unit defines or uses a resource, and a graph builder reports those edges.

**A `Resource:` line is the short form of one graph search:** the units that define or use the resource. Like every search, it watches which units are in its result, not what they contain. When a unit starts or stops defining or using the resource, the review goes stale. Where no graph builder reads an area, the line finds no units there and only tells the reviewer what the promise depends on.

Example: a Kubernetes manifest, a Prometheus rule file and the slice that emits an OpenTelemetry metric are units. The Deployment, the alert and the metric are resources.

**A setting is a resource of the kind `setting`.** Some units define a setting, such as `appsettings.json`, a Helm values file or the AppHost. Other units use it, such as the code that reads it. An entry writes `Resource: setting Payouts:Limits, in api`. The resource finder of a structure profile knows how its stack spells a setting. The separators that make two spellings one setting belong to that finder, such as `:` and `__` in .NET. So `Payouts:Limits` and `Payouts__Limits` are one setting.

**A structure profile finds resources with `[[resource]]` entries.** An entry names the resource's `kind`, and in `edge` whether the code it matches `defines` or `uses` the resource. It picks out code with the selections of `[[fact]]` and names the argument that holds the name. Or it picks out files with `files` and reads their keys with `keys`. Example: these entries of the payouts profile find the settings of `api` and the tables that its EF configurations map.

```toml
[[resource]]
kind = "setting"
edge = "uses"
select = [{ call = { receiver = ["Microsoft.Extensions.Configuration.IConfiguration"], method = ["GetValue", "GetSection"] } }]
name = "argument_text:0"
separators = [":", "__"]

[[resource]]
kind = "setting"
edge = "defines"
files = "**/appsettings*.json"
keys = "json"
separators = [":", "__"]

[[resource]]
kind = "table"
edge = "defines"
select = [{ call = { method = ["ToTable"] } }]
name = "argument_text:0"
```

The builder reports each edge as a row of the built-in fact `resource`. A name that the builder cannot read is unread, as for a route. The area of a resource comes from the project file, see below.

**An area in the project file may say where resources of a kind live, with `resources`.** A resource of a mapped kind lives in the mapped area. A resource of a kind with no entry lives in the area that the structure profile reads. The mapping stands on the `[[area]]` of the code, so one structure profile serves every project that uses it. An entry that names an undeclared area is a reading error. An entry may name only an area with no structure profile, such as the area of a database; an entry that names an area with a profile is a reading error too. The core applies the mapping, so a graph builder reports each edge in the area it reads and knows nothing of `resources`.

```toml
[[area]]
name = "api"
repository = "payouts"
resources = { table = "payouts-db" }
```

Example: the profile of `api` finds the table `payouts` through `ToTable`. The table lives in `payouts-db`, so an entry writes `Resource: table payouts, in payouts-db`. The kind `setting` has no entry, so the setting `Payouts:Limits` lives in `api`.

**A `resource` row holds the area of the resource and the area of the edge.** `area` is the area of the resource, and it is part of the resource's identity. `edge_area` and `unit` say where the builder found the edge. Example: the row for `ToTable("payouts")` in the unit `PayoutConfiguration` of `api` holds `area` `payouts-db`, `edge_area` `api` and `unit` `PayoutConfiguration`.

**A resource name that a builder could not read leaves the `Resource:` lines it could match without a lint finding.** When the builder of an area whose `resources` maps a kind reports a name of that kind that it could not read, the `Resource:` lines of that kind and of the mapped area give no finding. Example: a unit of `api` calls `ToTable(tableName)` with a variable, so lint reports no `Resource: table` line that names `payouts-db`.

**The builder writes the name of a resource with the first separator of its finder.** Example: `Payouts__Limits` is written `Payouts:Limits`. With `keys = "json"`, each key that holds a value is the path of its names from the top of the file, joined with that separator. Example: `{ "Payouts": { "Limits": 5 } }` in `appsettings.json` defines `Payouts:Limits`. A row from `files` names the unit that claims the file, and a file in no unit gives a row with no unit.

**A resource is not limited to infrastructure, and a code unit is never a resource.** A resource has a kind, a name and an area, and a path relative to its area only where the path is part of its identity. It is written `Resource: <kind> <name>, in <area>`, as in `Resource: table payouts, in payouts-db`. A Requirement measured over time may name its objective.

**A resource is named only when a promise depends on who else touches it.** Naming one makes no Check owed. A manifest is a unit; a cluster object is a resource only when something relies on its name. Example: a Requirement that says a payout is never sent twice names the table `payouts`, because a new script that writes to it can break the promise.

### Searches

**A search is one concept with two vocabularies:** text without a structure profile, and graph with one. A graph search reuses the selections of structure rules. A review watches the result of each `Search:` line of its entry.

| Search | What the review watches | Example |
| --- | --- | --- |
| text | which files match | `Search: text "ApprovePayout" in website/**` |
| lines | the matching lines | `Search: lines "app\.Use" in src/Api/Program.cs` |
| graph | the result that the graph gives | `Search: fact pipeline_step` |

**A lines search is preferred over a `file` root for a shared file.** An edit of another line of the file then keeps the review current.

**A text or lines search may end with `, in <area>`.** With it, the core searches the repository of that area from its root and keeps only the files of that area. Without it, the core searches the repository that holds the model. Example: `Search: text "PAYOUTS_TOKEN" in src/**, in cli` searches `payouts-cli` from its root and keeps the files of the area `cli`.

**A graph search over a declared fact is written as a `Search:` line.** The review record keeps its rows with their columns and without their line numbers, so a row that only moves changes nothing.

**Text searches are coarse, and only the author narrows them.**

Example: the structure profile of `api` declares a fact `pipeline_step`, one row for each step that `Program.cs` adds to the request pipeline, with the position of the step. An entry reads:

```text
### Requirement: payout-is-approved-only-by-finance
Unit: slice Payouts/ApprovePayout, in api
Search: fact pipeline_step
```

An agent moves the step that checks the role after the step that runs the endpoint. The rows of the search change, and the review goes stale. An agent adds a comment to `Program.cs`, and the review stays current.

### Tags

**Product code carries no Azimuth tags.** Tags exist only on tests.

- A Check with no marked test is a lint finding.
- The Check id is written once, in the marker. The step library reads it.

### The implementation plan

|  | Implementation plan | `realization.md` |
| --- | --- | --- |
| Belongs to | One change | The model |
| Says | What will be done | What is true of the code now |
| Written | Before the code | With the code |
| Holds | Tasks in order, units to add, change or delete, migration steps, proposed choices | Roots, and the choices that survived |
| After the change | Archived with the change, never an input again | Stays and is maintained |

**The plan is the file `plan.md` in the folder of its change.** It moves to `finished/` with the folder, and nothing reads it afterwards.

- **A choice starts in the plan as proposed.** It moves to `realization.md` only if the finished code follows it.
- **The plan has no history.** It says what remains to be done now.
- **A person approves the plan.** It is the cheapest place to control an agent, because no code exists yet.
- **A work package is a set of slices.** Only tests, apparatus and global units reference an operation, so a slice of one worker does not reference a slice of another. Shared units stay with the coordinator.

**A change needs a plan where a Requirement's review is required. The person reads the plan at the Intent stop.**

| Rule | Why |
| --- | --- |
| A change needs a plan when a Requirement that it adds or changes has a required review | the declaration says that how the Requirement is built matters. It buys a review after the code, and it buys the person's look before the code |
| A change with no such Requirement needs no plan | a routine change stays fast |
| A plan covers the whole change, also what the change builds for a Requirement whose review is not required | half a plan hides the migration and the units of the other half. A choice for such a Requirement moves to `realization.md` too, when the finished code follows it, and no review guards it there |
| The agent writes the plan in the Intent step, after the Scenarios and the Checks, and the person reads all three at the one stop | no further wait for a person |
| At that stop the plan holds the proposed choices, the units to add, change or delete, and the migration steps | a person can judge these before code exists. The order of the tasks is the agent's own |
| What somebody outside the system can observe is not in the plan. It is a Scenario. The addresses and the answers between the team's own components are in the plan | a person approves what the product does in the Scenarios, and how its parts talk to each other in the plan |
| At the hand over the agent names every proposed choice that the finished code does not follow, and says why | an approval of a plan that the Build silently left is worth nothing |
| The approval of the plan is a stop of the default process. No gate waits for it, and the server keeps no record of it | the review and the person's reading before the merge check the result |

**The cost.** The person may change a Scenario at the stop, and the plan then has to follow. For a large change the person asks for two sittings: the Scenarios first, and the plan after them.

Example: a change adds a Requirement about approval rights, and its review is required. At the Intent stop the person reads its Scenarios, the claims of its Checks, and a plan. The plan proposes one entity whose holder is a user or a team, one table, and one unique index over the holder and the account. The Build needs two indexes, one for each kind of holder. The hand over names the proposed choice that the code does not follow, and the reason.

**The plan and the model files have no heading for each topic. The default process asks the topics as questions.** The skill that writes a plan carries the list, and the brief of each review carries the same list.

| Question | What it catches |
| --- | --- |
| What data is added or changed, and how does the release before it run beside it? | A migration that breaks the running code |
| What do the team's own components promise each other? | A contract that only one side knows |
| Who may do it, and where is that enforced? | A guard that sits in the wrong place |
| How does a refusal reach the caller? | A validator that never runs, an error that nobody translates |
| What happens when two requests meet? | A race that only the database can decide |
| What can no longer be deleted? | A reference that stops an operation somebody builds later |

**A question with an answer becomes a proposed choice in the plan. A question with no answer leaves no line.** The file holds only what has content.

**The list belongs to the process and not to the core.** A project changes it in its installed skill, and a package for a stack brings questions of its own.

The cost. Nothing records that a question was asked. A plan that is silent about two requests at the same moment may mean "it cannot happen" or "nobody thought of it". The reviewer asks the same questions again, and that is the only guard.

Example: a plan for approval rights named the unique index that decides between two admins, because its author thought of it. It did not ask how a refusal reaches the caller. The answer would have been "through the validation step", and a look at that step would have shown that it skips every operation that answers nothing. A control found it instead, after the code was written.

### Sizes of work

**Work comes in three sizes. Only the largest needs an initiative, and so does work whose size is not known yet.**

| Size | What it needs |
| --- | --- |
| A fix that changes no intent | a branch and its work records. No folder |
| One change | a change folder with a proposal and, if needed, its own `sources/` |
| Several changes | an initiative with `initiative.md`, `decisions.md`, a map and shared `sources/` |
| Not known yet | an initiative from the start of the exploration, as for several changes |

**The core needs no folder at all.** The change page appears on the first sync from a branch, and an agent that fixes a failed Check under a grant writes no proposal. The change folder and the initiative belong to the process.

**A change belongs to an initiative only through the map.** The link goes one way.

- A change belongs to an initiative when a map lists its name. The proposal does not have to say anything.
- `azimuth change page` computes that initiative and its row from the maps, and shows them under the proposal.
- A proposal names the copies it took from the initiative: `sources/initiative.md` and snapshots. That is a reference to a text, not a membership.
- An initiative can be born late. Its first row is then the change that created it.

**An initiative whose cut gives one row stays an initiative.** It ends when that row finishes, as every initiative ends. A leftover of that row becomes a new row of the same map. Example: a person asks to explore partner payouts in a second currency. The cut gives one row, `payout-currency`, and the initiative finishes with it.

**The cost.** Whether one change is too big and should have been an initiative stays a judgment. The one-page rule for a proposal, below, is the only signal.

Example: in `payouts` a fix for a wrong status code in `Payouts/` is a branch with no folder. Renaming the partner routes from `…/transfers` to `…/payouts` changes Scenarios, so it is one change with a short proposal and no initiative. Instant payouts need many changes, so they get a map.

**A proposal has five parts and fits on one page.** Each part stands under a heading of its own, with the part's name.

| Part | Content |
| --- | --- |
| Outcome | what somebody can do or observe after the change that they cannot now, in their words |
| Sources | the sections of `sources/initiative.md` and the snapshots it relies on, and which part of each snapshot |
| Boundary | what it leaves out, each item with the name of its map row |
| Decisions | what this change settles, each with the alternative it rejects, one line each |
| Approver | who is expected to approve the Scenarios |

**It holds no Scenarios, no plan and no completion conditions.** Each of those has another home.

| What a proposal does not hold | Where it lives |
| --- | --- |
| Scenarios and the list of affected Requirements | the model. The change page computes what was added, changed and removed |
| What was asked, and findings | `initiative.md` and snapshots. For a change with no initiative, the request stands in the Outcome |
| Decisions that hold for several changes | `initiative.md`, with their history in `decisions.md` |
| Work left for later | rows in the map |
| Completion conditions | the gate computes them |
| Decisions made during implementation | Scenarios that a person approves, or code that a review reads |

**A proposal that does not fit on one page, or has two outcomes, is several changes.** A proposal is not edited after approval. A later decision becomes a Scenario, or a section of `initiative.md` with a line in `decisions.md`, never a new paragraph.

**A proposal is written from what its size of work gives it.** A change of an initiative is written from its row of the map. The row gives the change its name, and it names the sections of `initiative.md` and the snapshots that the change takes, and the rows that must be finished first. The agent reads what the row names, and not the whole folder. It copies `initiative.md` and the snapshots that the row names into the `sources/` of the change, and never `decisions.md`. A change with no initiative is written from the request of the person, and from `sources/` in its own folder when it has one. What the agent cannot find there, it asks the person and does not invent.

**A change with no initiative keeps the person's request in the Outcome of its proposal.** It has no request file. The person reads the Outcome at the proposal stop, so the request stands in words that the person agreed to. When the person chooses an initiative at that stop, the Outcome becomes the request at the top of `initiative.md`.

Example: a person asks for a reason on every refused payout. The Outcome of the proposal says: a partner sees why a payout was refused, in the answer of `POST /api/payouts`. The change folder holds no file for the request.

**The cost.** A one-page proposal says little about how the change will be built. A reader who wants that reads the Scenarios and the code. A proposal that describes the build becomes a second, unproven copy of the model.

Example: in `payouts` a proposal for a change that removes a set-aside feature reads as follows. Outcome: the API admits a request only from `website` with a user, and the removed code is gone from the target branch. Sources: two sections of `sources/initiative.md` and the snapshot of an earlier specification. Boundary: the old tables stay, see the map row that drops them. Decisions: a request with the removed service's credential is refused, instead of keeping the credential valid for a later service. Approver: the project owner.

**An initiative is a folder with `initiative.md`, `decisions.md`, `map.md` and `sources/`.** `initiative.md` holds the current analysis. `decisions.md` holds the history of the decisions. The map lists the candidate changes. `sources/` holds the outside pages that the work relies on.

**`initiative.md` starts with the request, then holds the capabilities and the design in sections.** The request says what the person wants, in words that the person agreed to. It does not quote the person's messages. Each `##` or `###` heading is the short name of its section and its address, and no two headings of the file are the same. A row of the map and a proposal cite a section by its heading.

Example: `initiative.md` of `instant-payouts` opens with the section "Request": a partner's payout reaches the card within a minute, and a payout above the partner's limit waits for a person. The sections "Partner keys", "Partner routes" and "Sending" follow.

**`initiative.md` is the current analysis and never a source of truth.** The model is the only truth. `initiative.md` binds nobody. When an approved Scenario differs from it, the Scenario holds, and nobody has to correct the initiative. A section carries no line that says who agreed to it.

Example: the section "Sending" says that a payout to a card is sent at once. During the change `instant-sending` the person approves a Scenario in which a payout above 10,000 waits for review. The Scenario holds, and "Sending" may stay as it was.

**`decisions.md` is a log that only grows.** Nobody edits a line in it. It has one heading for each day, `## <date>, agreed by <person>`, and one line for each decision under that heading. A line names the section of `initiative.md` that the decision changed, says the decision in a few words, and names what it replaces. A correction is a new line.

| Rule | Why |
| --- | --- |
| A decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit | the section says what holds now, and the line says when it changed and what it replaced |
| A change never copies `decisions.md`, and a proposal never cites it | a change takes the analysis as it stands, and the history is not part of it |
| `decisions.md` stays with the initiative, also in `initiatives/finished/` | a reader learns how the analysis reached its current form |

Example:

```text
## 2026-11-19, agreed by the project owner
- Sending: deploy after each merge; replaces "deploy only after all changes".
- Partner keys: a key belongs to a partner, not to a user; new.
```

The cost. A line of `decisions.md` is short. The reasons stand in `initiative.md` only as they are now, and the earlier reasons stay in git.

The word names the work, not the talk. Exploring is how a person and an agent work an initiative out, and it leaves nothing in the tree of its own.

The cost. Other tools call similar things an epic or a project, and Jira's planning has an "initiative" above its epics, so a reader may expect a tracker item. An initiative here is a folder in the tree.

Example: `instant-payouts` in `payouts` is an initiative. The talk in which its owner and an agent split it into rows was its exploration.

```
| Change              | Takes from                                     | After        |
|---------------------|------------------------------------------------|--------------|
| api-keys            | initiative, "Partner keys"                     |              |
| partner-routes-v1   | initiative, "Partner routes"                   | api-keys     |
| instant-sending     | journey-requirements, sections 2-4; "Sending"  | api-keys     |
```

The table shows the form only. It is not a split of any real work.

| Rule | Why |
| --- | --- |
| A row carries the name its change will get, or `initiative <name>` for a child initiative | the state is then computed: not started, open on a branch, or finished on the target branch. Nobody types it |
| "After" names rows that must be finished first | it is the only ordering. The core does not read it, and the default process does |
| The map is edited freely, in ordinary commits | a plan for work not yet started is wrong by design |
| An initiative is never approved | a person approves each proposal, at its own stop or, for a change of an initiative, at the Intent stop, and that is the only decision |
| A row may exist with no change behind it for as long as needed | that is how deferred work stays visible |
| Whoever writes a section of `initiative.md` adds its heading to every row it bears on, in the same commit | the agent of a row reads what the row names and not the whole folder, so a section that no row names never reaches a change |
| After its names, a row may say in one line which part of a snapshot its change takes, or what the work is when no section says it. A decision is never written only in a row | the agent of the row knows what to read and why, and a decision stays in `initiative.md`, with its history in `decisions.md` |
| A row is deleted only in a commit that adds a line to `decisions.md` saying why | a reader sees why planned work was dropped without reading the history of the map |

**Until a command computes it, the agent reads the state of a row from the target branch.** A row is finished when the folder of its change stands there, in `changes/` or in `changes/finished/`. A deleted row is gone from the map.

The cost. A change that merged with no folder leaves its row looking unfinished. The design gives every change a folder, so only a fix that was wrongly given a row shows this.

Example: in `payouts` the row `approval-rights` is finished, because `azimuth/changes/approval-rights/` stands on `main`. The initiative `instant-payouts` has not ended, because `approval-rights-admin` has no folder there.

**Why the map may change and a proposal may not.** A proposal records what was understood when one change started. A map is a plan for work not yet started.

**The cost.** The map is free text that nothing verifies. A row that was split or dropped without an edit misleads the next agent. The only guard is the computed state, which shows a row whose change never appeared. Whether a section bears on a row is a judgment. A section left out of a row stays unseen by that row's change, which may then decide again what was decided. A line in a row is a second, shorter wording of a section. Where the two differ, the section holds. A row dropped for a trivial reason costs a line in `decisions.md` too.

Example: an initiative in `payouts` lists eight candidates with a column for dependencies. When one candidate was split, a section was added under the table to explain it. Under these rules the table itself is edited: the row becomes two rows, and git keeps the earlier version.

Example: in `payouts` the section "The approvals page" was written in the same commit that added it to two rows, `approval-rights` and `approval-rights-admin`.

Example: in `payouts` the row `payout-date-by-the-finance-users-day` names a section and the snapshot of an inventory, and adds one line: three payout operations count "today" in UTC, and the date picker of a finance user counts it in the user's own time.

Example: if the row `further-currencies` of `payouts` were dropped, the same commit would add a line such as "- Currencies: no further currencies, because no partner pays outside the euro area; the row further-currencies is deleted." to `decisions.md`, under the heading of that day.

**A row of the map may name a child initiative instead of a change, at any depth.** The row's first column then holds `initiative <name>` in place of a change name. The child is an initiative like any other, with `initiative.md`, `decisions.md`, `map.md` and `sources/`. Its own map may name changes and children of its own.

Example: the initiative `partner-platform` in `payouts` has this map.

```
| Change                        | Takes from                              | After            |
|-------------------------------|-----------------------------------------|------------------|
| initiative partner-onboarding | initiative, "Onboarding"                |                  |
| initiative partner-payouts-v2 | partner-terms, section 3; "Payouts v2"  | partner-api-keys |
| partner-api-keys              | initiative, "Partner keys"              |                  |
```

| Rule | Why |
| --- | --- |
| Every initiative stands at `azimuth/initiatives/<name>/`, whatever its depth | the name alone finds the folder, as it does for a change. A row can move to another map, and the child's folder stays where it is |
| The parent's row is the only link. The child's files do not name the parent | the link goes one way, as it does for a change |
| A child copies the snapshots that its row names into its own `sources/`. It never copies `initiative.md` or `decisions.md` | a child is never approved, so no text has to stay fixed for it |
| A child reads the sections of its direct parent's `initiative.md` that its row names, where they stand | the parent cannot finish while the child's row is unfinished, so its `initiative.md` is always in the tree |
| The child then writes its own request at the top of its `initiative.md`, for its part of the work | the request says what this part is for, in words that the person agreed to |
| Lint compares every file in the child's `sources/` with the file under the same path in the parent's `sources/`. It makes no exception for a file named `initiative.md` | only a change keeps a copy of `initiative.md`, as the text that its Scenarios were approved against |
| Where the parent and the child say different things, neither wins | `initiative.md` binds nobody, and the model is the only truth. The parent's sections record the thinking when the child was cut, and nobody has to correct the parent |
| A row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch | a parent then finishes only after its whole subtree |
| In "After", a child is named as in its first column, `initiative <name>`. A row after a child waits until the child is finished. No change of a child starts before the rows in the child's own "After" are finished | a child is one row of its parent's plan, so it waits and is waited for as a whole |
| A cycle of initiatives through the rows of their maps is a lint finding. A row that names the initiative of its own map is a cycle too | no initiative in a cycle could ever finish |
| A row that names an initiative with no folder is no finding. Its state is not started | a row may exist with nothing behind it for as long as needed, as the row of a change that has not started does |
| A deleted row leaves the child as an initiative with no parent | the row was the only link |
| Rows in two maps that name one child are a lint finding | a child copies from one parent, and lint compares its copies with that parent's |
| Rows in two maps that list one change are a lint finding too | a change copies from one initiative, and lint compares its copies with that initiative's |

Example: `partner-onboarding` stands at `azimuth/initiatives/partner-onboarding/`, and not inside the folder of `partner-platform`. Its `initiative.md` does not name `partner-platform`.

Example: `partner-payouts-v2` starts by copying `sources/partner-terms.md` of `partner-platform`, which its row names, into its own `sources/`. It reads the section "Payouts v2" in the `initiative.md` of `partner-platform`, where it stands. It then writes its request: a partner sees the fee of each payout under the new terms. Suppose its own map later gets a row `initiative partner-payout-currencies`. That grandchild reads the sections that its row names in the `initiative.md` of `partner-payouts-v2`, and never the one of `partner-platform`.

Example: the section "Onboarding" of `partner-platform` says that a partner signs the terms during onboarding. The exploration of `partner-onboarding` decides that a partner signs them before the first payout instead. Neither file wins. The Scenario that a person approves holds, and "Onboarding" in the parent may stay as it was.

Example: on `main`, `azimuth/initiatives/finished/2026-12-18-partner-onboarding/` stands, so the row `initiative partner-onboarding` is finished. `partner-platform` stays open, because `partner-payouts-v2` is not under `azimuth/initiatives/finished/` yet.

Example: if the map of `partner-payouts-v2` had a row `initiative partner-platform`, lint would report a cycle of the two initiatives. The row `initiative partner-payout-currencies` gives no finding while that folder does not exist. Its state is not started.

Example: suppose the maps of `instant-payouts` and `partner-platform` both list `payout-currency`. Lint reports `payout-currency` in one finding, which names both maps. While the finding stands, copy lint and the change page take both initiatives into account.

**The cost.** The tree shows no depth. A reader finds the parent of a child only by searching the maps for `initiative <name>`. The child reads its parent's `initiative.md` as it stands now. A section that the parent changed after the child started keeps its earlier words only in git. A parent and a child can say different things about one part, and only git shows which was written later. A finished child moves to `initiatives/finished/` with the next change, and its parent moves only with a change after that, because the state of a row is read from the target branch. A tree of three levels closes over three changes.

**Every leftover of a change is a row in the map. The model never holds a promise.**

| Leftover | Where it goes |
| --- | --- |
| Work not started | a row in the map |
| A release toggle to remove | a row in the map |
| The contract half of an expand and contract migration | a row in the map |
| A Scenario that is wanted and not built | `initiative.md` and a row. Not the model |
| Evidence that is weak or owed | nowhere. Status already shows it |

- The model says only what is built. A Requirement appears with the change that builds it, so no Requirement on the target branch ever waits for code.
- A change that leaves something adds its row before it merges. The reviewing agent of the default process asks at the end: what does this change leave undone, and does the map say so?
- An initiative ends when every row is finished or deleted. A line under "Not cut yet" keeps it open, until the line is cut into rows or dropped with a line in `decisions.md` that says why. The next change then moves its folder to `initiatives/finished/`, the same way as a change folder, with the date of the folder's arrival in front of its name.
- Later: lint reports an initiative in `initiatives/finished/` whose map has a row with no change folder in the tree, or a row that names a child with no folder in `initiatives/finished/`.
- A change with no initiative that leaves something adds its rows to an open initiative that the work belongs to. Only when none fits does it create one, with itself as the first row.
- A change of an initiative that is part of a tree of initiatives adds a leftover to the map of the initiative in that tree that the work belongs to. At the hand over the agent names the map, and the person may choose another.
- A new initiative starts `initiative.md` with a request that the agent writes for the work its rows hold, not for the change. The person reads it at the hand over, together with the initiative's name. `decisions.md` starts empty.
- At the hand over the agent names the initiative that it chose. For a new one it proposes a name for the work that the map holds, not for the change. The person may choose another or rename it before the merge.

**The cost.** The core computes none of this. A forgotten toggle stays forgotten if nobody wrote the row. The person reads one more name at the hand over. The agent judges where the work belongs. A wrong choice ties unrelated work together until the person corrects it at the hand over.

**What a change finds is repaired inside it or becomes a row, by one test: does it make a Scenario of this change untrue?**

| Found during a change | Where it goes |
| --- | --- |
| A fault that makes an approved Scenario of this change untrue | repaired inside the change |
| A fault older than the change, outside what the change promises | a row in the map |
| A repair that no test can reach, or half of a wider repair | a limit named at the hand over, and a row |

The person may choose otherwise at any stop, and the agent follows the person.

The cost. An older fault that the agent saw stays in the product until its row is done. The test needs a promise to measure against, so a change with vague Scenarios keeps less inside than it should.

Example: while it builds `gift-card-payment`, the agent finds that an order total rounds wrongly in a currency with no cents. The fault is older than the change, and no Scenario of the change speaks of rounding, so it becomes the row `round-totals-without-cents`. The agent also finds that a card is refused when it covers the total exactly. An approved Scenario says that a card can pay a whole order, so that is repaired inside.

Example: `FeatureFlagsOptions` in `payouts` has the flags `InstantPayouts` and `BulkImport`, and the project's rules say that deleting a flag is part of "done". The map of `instant-payouts` gets a row such as `remove-bulk-import-flag`, with "After" naming the change that ships bulk import. The flag is then visible work with a name, and its state is computed like any other row.

Example: the change that renames the partner routes from `…/transfers` to `…/payouts` keeps the old routes for one release. It creates the initiative `partner-routes` with two rows: itself, and `remove-old-partner-routes`.

Example, with a supposed change: a change with no initiative adds a second flag to the payout pages of `payouts`. The row for removing that flag goes into the open initiative `instant-payouts`, not into a new one.

**Change folders and initiatives live in the repository that holds the model.** A change is a change of intent, and intent lives in the model. A repository without Requirements has nothing to propose.

| Rule | Why |
| --- | --- |
| Change folders and initiatives live in the repository that holds the model | intent, initiatives and proposals stay in one place |
| A change may touch code in several repositories of the project. It is still one change with one name | the unit is the intent, not the repository |
| In the other repositories the change is only a branch. Its work records carry the change name | that label ties the branches together |
| A row of the map is a plain change name, or `initiative <name>` for a child initiative | no repository column is needed |
| Only a row that names a child initiative, and work under another model, get a prefixed row | `initiative` says that the row is no change, and work under another model is another project with its own approvals |

**The cost.** An agent that edits code in another repository must also have the model repository checked out, because the proposal, the plan and the snapshots are there. A change merges in more than one place, and the merges are not atomic.

Example: the change `bulk-import` has its folder in `payouts` at `azimuth/changes/bulk-import/`. It adds Scenarios in `payouts` and Rust code in the repository `payouts-cli`. There are two branches and two pull requests, and one change page.

### Exploring

**An exploration starts when a person asks for one, or when the person chooses it at the proposal stop of a change with no initiative.** When a proposal would not fit on one page or has two outcomes, the agent says so at that stop and asks: one change, or an initiative. It does not stop earlier for it. When the person chooses one change, that answer approves the proposal as it is. When the person chooses an initiative, the agent moves the snapshots of the change folder into the initiative's `sources/`, writes the proposal's Outcome as the request at the top of `initiative.md`, and deletes the folder with its proposal. The initiative starts from that request.

**`initiative.md` is written first, with the request at its top.** The agent writes the request before it asks anything, and the person agrees to its words. The agent takes a snapshot of every page that the request names. Later, only what stands in `initiative.md` in words that the person agreed to counts as the person's.

The cost. A proposal for work that turns out to be an initiative is written and then set aside. Writing the request down first slows the opening of the talk.

Example: a person asks a web shop's agent for gift cards and for a store balance that refunds go to. The proposal has two outcomes: a customer can pay with a gift card, and a customer keeps a balance. At the stop the agent says so, and the person chooses an initiative. Its first file is `initiative.md`, with the request: a customer can pay with a gift card, and a refund goes to a store balance. The next is `sources/pricing.md`, the snapshot of the pricing page that the message links.

**Before its first question, the agent reads the snapshots and the code that the request touches. It asks the person only what neither answers.**

**The exploration asks its topics as questions, as the plan does.** The skill for an exploration carries the list.

| Question | What it catches |
| --- | --- |
| Who uses it, and who keeps it running? | a role found after the rows are cut, such as support, finance or an operator |
| Who may see or do what, and who may not? | a page or a field shown to the wrong person, and access that no row grants |
| What exists today that it replaces, changes or must leave as it is? | a row that breaks a promise of the running product, and existing data that no row moves |
| Which other systems does it talk to, and who owns them? | a connection to another system with no row, and a row that waits for another team |
| What goes wrong, and who puts it right? | a row with no way back: no retry, no reversal and no manual fix |
| Which laws or contracts bind it? | records that must be kept or erased, and checks that must come before an action |
| In which countries and languages must it work? | currencies, formats, time zones and text that only one market can read |
| How does it reach production and its users? | a toggle, a start for some users first, or the second half of a migration with no row |

**A question is on the list when a late answer to it breaks rows already cut.** An answer that adds a new feature costs little, because the map takes it as a new row. An answer that changes a feature already in a row breaks that row. Example: asked only after the rows are cut, "What goes wrong, and who puts it right?" shows that a sent payout must be reversible, so the row `payout-send` is cut again before it starts.

**A question with an answer becomes a section of `initiative.md`, with a line in `decisions.md`. When the answer adds work, that work also gets a row, which names the section. A question that does not apply leaves nothing.** Example: the answer "behind a toggle for partners first" becomes the section "Release" of `initiative.md`, and the row `partner-toggle-removal` names "Release".

The cost. A fixed list asks some questions that do not apply, and the person answers "no" to them. It catches only what it lists.

Example: for the gift cards the agent asks in which countries the shop sells. The person answers that a card bought in one country cannot be spent in another. That becomes the section "Countries" and a line in `decisions.md`, and nobody finds the rule only after the payment row is built.

**The agent asks one question at a time.**

**When the person's own view is not known yet, the question is open and carries no example answer.** Options come after the answer, not before it.

**For a decision, the agent lays out three real approaches and recommends one. When only two are real, it shows two and says why there is no third.** It shows the exact words of the section, its cost and one example, and writes the section only after the person agrees to those words.

**Before it shows a decision, the agent tries it on cases that it invents: the edge of a rule, two rules at once, a thing that changes while it is in use.** A case that the decision does not answer becomes a question.

**`initiative.md` holds words that the person agreed to, and quotes nobody.** The agent words the decision, and the person agrees to the words or changes them. The heading of the day in `decisions.md` names who agreed.

The cost. The talk takes more turns than a round of many questions. A person who agrees to the agent's words holds a decision they did not word, and nothing in the file shows it.

Example: for the gift cards the agent asks what should happen to the money on a card that expires. The person answers "It goes to the balance." The agent then tries a card bought by someone with no account. The answer does not cover it, so that becomes the next question. The section "Expiry" then says that the money on an expired card goes to the balance, and gives the rule for a buyer with no account, in words that the person agreed to.

**The agent cuts the work into rows, each one change: one outcome, and a proposal that will fit on one page.**

**A part that needs several changes of its own is cut as one row that names a child initiative.** The cut does not split that part into rows of the parent's map. The child's exploration splits it later, in the child's own map.

Example: in `partner-platform` the onboarding of a partner needs a sign-up page, a check of the partner's papers and the signing of the terms. That is several changes, so the cut gives one row `initiative partner-onboarding`.

**The exploration of a child starts when a person asks for it, from the child's row, as a change starts from its row.** The agent reads what the row names, and not the whole folder of the parent. It first copies the snapshots that the row names into the child's `sources/`. It reads the sections of the parent's `initiative.md` that the row names, where they stand. It copies no `initiative.md`. It then writes the child's request, before it asks anything. A fresh reader reads the row of a child as the child's exploration will.

Example: a person asks for the exploration of `partner-payouts-v2`. The agent reads the section "Payouts v2" and section 3 of `partner-terms`, as the row names. It copies `partner-terms.md` into the `sources/` of `partner-payouts-v2`, and no `initiative.md`. It then writes the request of `partner-payouts-v2`, and the person agrees to its words.

**A row that is cut again before its Intent step may become a row that names a child.** Example: the change of the row `partner-api-keys` finds that keys need a rotation page and an audit page, each with an outcome of its own. The agent proposes to cut the row again as `initiative partner-keys`, and the person agrees. The row `initiative partner-payouts-v2` then names `initiative partner-keys` in "After".

**A row is cut by what somebody can do after it, not by layer.** A row for one layer is allowed when it can be deployed alone and is useful alone. Its section in `initiative.md` then says what nobody can do between it and the row that completes it.

**What is not understood yet stays uncut.** The map names it in one line in a part "Not cut yet", and the agent cuts it only when a question about it can be stated precisely.

**The cut names its order in the map's column "After".** A row waits only for the rows that it really needs.

**Before the first row starts, the person reads the cut: whether each row is one outcome, whether anything is missing or doubled, and whether "After" is right.**

The cost. A row cut by what somebody can do often touches every layer, so rows are larger. The uncut part can stay uncut for a long time, and nothing reminds anyone of it.

Example: the gift-card initiative is cut into `gift-card-sale`, `gift-card-payment` and `store-balance`. Card expiry is not understood yet, so it stands under "Not cut yet" in one line. A row `gift-card-tables` for the database alone is not cut, because nobody can do anything after it.

**After the cut, and before the person reads it, a session that took no part in the talk reads each row as its change will: the row and what it names, not the whole folder.** It reports only where an agent writing that proposal would have to guess, and where a wrong guess would matter.

**The person reads the findings together with the cut. A finding is repaired in the map, or in `initiative.md` with a line in `decisions.md`, never in the talk alone.**

The cost. One more session per initiative, and its findings add turns before any change starts. The reader finds only gaps that a row leaves open. A wrong decision that is clearly written passes.

Example: the reader takes the row `gift-card-payment` and the files it names. They say that a card pays, but not whether a card and the balance can pay one order together. A wrong guess would change the checkout, so the reader reports it. The person decides it. The agent writes the section "A card and the balance on one order" and a line in `decisions.md`, and the row then names that section.

**An exploration opens again for one decision when a change finds that a decision holds for several changes.** The agent of the change asks it as the exploration asks: one question at a time, with real approaches and invented cases. It writes the decision into a section of the initiative's `initiative.md`, adds a line to `decisions.md`, and adds the heading of the section to every row that it bears on. A row that the decision makes wrong is changed or deleted in the same commit. A change with no initiative writes the decision into an open initiative that the work belongs to. Only when none fits does it create one, with itself as the first row, as it does for its leftovers.

**A finished row is not opened again.** What the decision asks of it becomes a new row.

The cost. The change waits for the person's decision. A row that the decision changes may already be running in another change.

Example: while it builds `gift-card-sale`, the agent finds that the shop must keep the buyer's country for every card. That holds for the payment and the balance too. The agent asks, writes the section "A card keeps its country" and a line in `decisions.md`, and adds that heading to the rows `gift-card-payment` and `store-balance`.

**Later, at the server rung: scheduling becomes an act of a person recorded on the server, and the column "After" leaves the map.** A scheduling record names a row of a map on the target branch, the row's owner and approver, and the changes it waits for. Coordinators then take the ready changes of several initiatives in the order they were scheduled, each in its own worktree, and never more at once than one approver may hold. The agent's questions and the person's answers become records on the change, each keyed by the content it covered, as an approval of Scenarios is. The change folder and the initiative become content, so a person with no checkout reads them on the pages.

The cost. Until then a developer picks the next ready row, nothing but a pushed branch shows that it is taken, and the order lives in a column that nothing verifies.

### Snapshots

**A source is what a proposal relies on: a section of `initiative.md` or a snapshot of an outside page.** The model says what is built, and it is written increment by increment. The proposal names its sources in its part Sources.

**A snapshot is a copy of an outside page, and it lives in `sources/`.** An initiative and a change folder each have that folder.

| Rule | Why |
| --- | --- |
| One snapshot is one file in `sources/`, with its address, version and date at the top | the agents and the approver compare against a fixed text |
| A snapshot is never edited. A newer version of the page comes in as a new snapshot | the diff between the two shows what moved |
| `sources/` holds only snapshots, and in a change folder also its copy of `initiative.md`. The request stands in `initiative.md`, or in the Outcome of a change with no initiative, and the decisions stand in `initiative.md` and `decisions.md` | a file in `sources/` is always a fixed text |
| A change of an initiative copies `initiative.md` and the snapshots that its row names into its own `sources/`, and never `decisions.md` | the change folder is whole by itself, and it moves to `finished/` as one piece |
| A child initiative copies the snapshots that its row names into its own `sources/`, and never `initiative.md` or `decisions.md` | a child is never approved, and its parent stays in the tree until the child finishes. Its own changes copy from it as from any initiative |

**Every change folder holds what its proposal relies on, and the proposal names each source by its path from that folder.** A proposal and what it cites then share one fate, and the path survives the move to `finished/`.

- A copy is the whole file, unchanged, under the same path inside `sources/`. An excerpt would be an edited snapshot. The proposal says which part it takes.
- `sources/initiative.md` is the initiative as it stood when the change started. The proposal cites its sections by their headings.
- A snapshot that several changes need is first taken into the initiative's `sources/`. The initiative is the pool, and the row of the map names what to copy from it.
- A snapshot that only one change needs is taken into the folder of that change and nowhere else.
- A copy is not touched when the initiative changes later or a newer snapshot comes in. The folder shows what was understood when the change started.

The cost. A document that ten changes rely on stands ten times in the tree. Git stores equal content once, so only the checkout grows. Nothing verifies yet that a copy equals its origin, or that a path in a proposal names a file. Lint reports both from increment 3 on.

Example: suppose `initiative.md` of `instant-payouts` is 40 KB, and its largest snapshot is 90 KB. A change that relies on three sections and on that snapshot copies two files. Its proposal names `sources/initiative.md` with the sections "Partner keys", "Partner routes" and "Sending", and `sources/journey-requirements.md`.

**Lint reads the proposals of the open changes, the folders at the top of `azimuth/changes/`.** A finished change is not read again. The Sources part is the text under the heading `Sources`, and a path there is a text in backticks that starts with `sources/`. A text such as `POST /api/payouts` or an address is no path. The origin of a copy is the file under the same path in `sources/` of the initiative whose map lists the change, in `initiatives/` or in `initiatives/finished/`. While two maps list the change, a copy that equals the file of either initiative gives no finding. `sources/initiative.md` has no origin to compare with, because the initiative changes after the change starts. Example: the proposal of `instant-sending` names `sources/journey-requirements.md` and the row `api-keys`. Lint checks the first and not the second.

**Lint also reads the copies of the open initiatives, the folders at the top of `azimuth/initiatives/`.** The origin of a copy in a child's `sources/` is the file under the same path in `sources/` of the initiative whose map names the child. A child copies no `initiative.md`, so every file in its `sources/` is compared in the same way. The parent's `initiative.md` stands outside `sources/`, so it is never an origin. A snapshot that the parent does not hold has no origin, and gives no finding. Example: lint compares `sources/partner-terms.md` of `partner-payouts-v2` with `sources/partner-terms.md` of `partner-platform`. The `initiative.md` of `partner-platform` is compared with nothing.

**Azimuth ships no downloader, and the core never parses the folder.** A person, or an agent with a connector, takes the snapshot. The default process tells the author and the reviewing agent to read it.

**Why the tree and not the server.** In the tree a snapshot works on the core rung, and an agent with no network can read it.

**Three costs.**

- Conversion loses content. A requirement that exists only in a diagram is invisible to the agents.
- The copy is readable by everyone with access to the repository.
- An author could edit a snapshot to fit its Scenarios. The guard is the authorship record per file, so the change page can show who changed a snapshot.

Example: in `payouts` the folder of the `instant-sending` change holds, for example, 14 entries. Its `proposal.md` links to seven of them, such as `journey-requirements.md`. Under this rule those seven sit in `sources/`, and working files such as a plan stay outside it.

### Increments

**A change is a sequence of increments.** Each increment has three reviewed units: intent, realization with code, verification with Checks.

The word slice belongs to the vertical-slice structure profile only.

To be discussed: what the reviewer judges and records, who reviews, and when.

### How a change ends

**A change ends with its merge.** There is no finalize step, and the merge gate is the only gate. The model is edited in place and records live on the server, so nothing is left to apply or close.

**Finished change folders live in `changes/finished/`, each with the date of its arrival in front of its name. The next change moves them there.**

| Rule | Why |
| --- | --- |
| At the start of a change, the default process moves every change folder that already exists on the target branch into `changes/finished/` | at that moment "finished" is certainly true, and no acceptance is disturbed |
| The moved folder is named `<date>-<name>`. The date is the day on which the folder arrived on the target branch. The process reads it from git, in UTC | the folder then reads as a history, and old folders are found by their age |
| The core finds a change by its name in either place, and does not read the date | a folder that was not moved yet breaks nothing, and the name stays the identity of a change |
| Nothing verifies the move and no gate waits for it | a forgotten move is repaired by the next change |
| Two branches that move the same folder merge without conflict | both made the same rename, because both read the same date from git and nobody types it |
| A change name is never used twice. Lint refuses a name that already exists on the target branch, with a date in front of it or without | the folder and the page stay addressable |
| A team may delete old change folders in an ordinary commit | nothing is computed from them |

**An initiative name is never used twice either.** The arrival day and the folder in `initiatives/finished/` then name one initiative.

The cost. Nothing verifies it. A reused name makes the command of the skill print the day of the earlier folder.

Example: after `instant-payouts` in `payouts` has finished, the next work on instant payouts gets a new name, such as `instant-payouts-abroad`, and not `instant-payouts` again.

**The result.** On any change branch, `changes/` holds only open changes at the top and everything else under `finished/`.

**Why the move is not the last step of the change.** Before acceptance the folder would say "finished" while fixes may still come, and the gate would have to verify the move, which is a finalize step again. After the merge someone would have to push to the target branch every time.

**The cost.** On the target branch a folder stays at the top between its merge and the start of the next change. Nobody works there. The date does not order the changes of one day: inside a day the folders sort by name.

After a fast-forward git keeps no trace of the arrival. The date is then the day of the commit that first brought the folder, which can be earlier than the arrival. Two branches still read the same day.

The process reads the day in a clone that has the whole history of the target branch. In a shallow clone the day can be wrong.

**After merge the change page is frozen and stays on the server.** Its records are keyed by content, so they remain true whatever happens to the commits.

Example: the `bulk-import` change in `payouts` merges on 2 December 2026 with its folder at `azimuth/changes/bulk-import/`. A week later a change for partner keys starts. Its first commit moves the folder to `azimuth/changes/finished/2026-12-02-bulk-import/`. From then on the branch shows one open folder.

## Claims, structure and explanations

Requirements, Scenarios, roots and choices are not always enough to understand a system. People also need diagrams, state machines and flows. Each piece of such information is one of three kinds, and the kind decides where it lives.

**What matters is what keeps the information true after the code changes.**

| Kind | Test | Where it lives | What keeps it true |
| --- | --- | --- | --- |
| A claim | It can be false, and that would be a defect | Inside a Requirement in `intent.md`, as text | The approval and the reviews cover it by digest. Checks prove the Scenarios beside it |
| A structure | It can be read from the code | Nowhere by hand. A command or a generated view computes it | It is computed from the code and the model |
| An explanation | It helps a reader. A wrong one misleads but is not a defect | A view: a `README.md` that a person writes, or a slot of a generated view that an agent writes | It is marked stale when what it describes changes |

**Only a claim enters the intent file.**

**A state machine is a claim, not an illustration.** Each allowed transition is a Scenario, and so is the rule that nothing else is allowed. The diagram sits in the Requirement and is part of what is approved.

**A structure is never written by hand.** Units, dependencies, entity diagrams and the roots a Requirement rests on are derived views.

**A stale explanation is shown and never blocks.** A project may make the generated part of a view block, see Views.

**Diagrams are text.** Mermaid or a similar notation. Text can be compared, hashed and written by an agent. The server or the editor draws it.

**Free documents stay outside Azimuth.** `docs/`, notes and wiki pages are never read by status, lint, a gate or an owed computation.

Example: `PayoutState` has seven states. The machine with its transitions is a claim and belongs to a Requirement. The list of the seven states is a structure, derived from the enum. How a payout travels from `payouts-cli` through `api` and `worker` to the bank crosses several Requirements, so it is a sequence diagram in an explanation.

**An explanation must not grow into a description of the code.** Its guards are the staleness mark and a size that the reviewer enforces.

Later: a method package takes a declared state machine and generates the transition tests from it, so the diagram and the Checks cannot drift apart.

### Languages

**Structure words stay English in every project.** `Requirement`, `Scenario`, `Context:` and the other structure words are syntax, like keywords in code. They are not translated, also in a project whose Scenarios are written in Russian.

**A word is capitalized when it names an element that evidence is held against.** Requirement, Scenario and Check keep their capital letter in prose. Every other word is written in lower case, also one that a structure word introduces: capability, mechanism, pattern, term, choice, area, component, model, review.

**The content of the model is in the team's language.** Titles, Scenarios, terms and choices can be written in any language.

**A project declares no language.** The default guidance says: write in the language of the text you add to or judge. A new project takes its language from the team's own instruction file. A project may mix languages, for example one capability in Russian and another in English. The core needs a language for nothing, and term use is judged by the reviewer, not matched by lint.

**An id is written by hand in lowercase Latin letters, digits and hyphens.** It is never derived from a title. Ids end up in markers in test code, in folder names, in URLs and in command arguments. A Latin "c" and a Cyrillic «с» look the same, and macOS treats `Catalog` and `catalog` as one folder while Linux sees two.

**The id is the stable handle and the title is content.** A title may be in any language and is free to change. Changing a title makes the approval stale, as any content change does. It does not change identity, so no marker and no record breaks.

Example: a Requirement titled «Поиск в выбранном городе» gets an id such as `search-in-selected-city`, written once by its author.

Open: which languages the pages of the server and the documentation are translated into. English, Russian and Kazakh are being considered. CLI output stays English.

## Views

**A view is a document that code generates for people, and that an agent sometimes completes.** It shows what Azimuth knows in a form that a person reads quickly, such as a diagram of the components or a list of reasons. It can go stale, and Azimuth says when it is. A view judges nothing.

Example: the view `container-map` of `payouts` draws `website`, `api`, `worker`, `postgres` and `bank`, and the routes between them. It is built from the project file and the `link` rows, so it goes stale when a route is added.

### What a view reads

**Nothing reads a view.** No status, gate, owed computation, lint finding about anything else, or other view takes anything from the content of a view. Only the checks of the view itself read its file, to say whether it is current. A view may link to another view.

Example: `capability-map` links to `traceability`. A wrong line in `traceability` changes no status and no other view.

**A generator may read all the truth that Azimuth has.** That is the facts; the model with its Requirements, reasons, Scenarios, Checks, realization and terms; status and evidence; the maps and the `decisions.md` of initiatives; history; measurements; and the other checkouts of the project. Nothing reads a view, so a view that shows status or cost cannot carry it into status.

Example: a team's generator lists each Requirement under `money/payouts` with its `Reason:` lines and the commits that changed it.

**A generator asks the core questions, and the core records each question with a digest of its answer.** The core starts the generator as a command, with no shell, in an empty folder of its own, so a generator that opens a file of the repository by a relative path finds nothing. The generator writes each question as one line of JSON on its standard output, and the core writes each answer as one line on the generator's standard input. The questions use words that Azimuth already has: facts with the `where` tests of structure rules, units, model elements by id, the capability tree, the text of a file, records, and the commits that touched a model element. A commit touched a model element when the element's text differs between the commit and its first parent. The generator's last line names the format `view-output-1` and holds the text, the slots and the blind spots. The questions with the digests of their answers are the view's read log. Before any question, the core writes one line on the generator's standard input with the format `view-input-1`, the name of the view and its `params`. Its fields are `format`, `view` and `params`, which is `{}` for a view with none. Example: `{"format":"view-input-1","view":"payout-lifecycle","params":{"capability":"money/payouts"}}`. The method digest covers the `params` too, so a changed parameter makes the view stale.

Example: `container-map` asks for the `link` rows with the columns `kind`, `from_component` and `to_component`, counted. The answer holds no addresses, so a renamed path changes nothing in the read log.

**A view goes stale only when an answer that it used changes.** To find out, the core asks the questions of the read log again against the current tree and compares the digests. No generator runs for that. The digests follow the scheme `view-1`. The inputs digest is SHA-256 over the read log in the canonical form of RFC 8785. The method digest covers the generator's name and version, or the object ids of the files of a team's generator, and the scheme names. A new version of a generator makes each of its views stale once.

Example: an agent adds a Scenario to `payout-above-the-limit-is-refused`. `container-map` asked nothing about Scenarios, so it stays current. `capability-map` counted Scenarios, so it goes stale.

The cost. The core needs a vocabulary of questions, and a replay costs as much as the questions. A question about facts needs a graph builder, as every reading command does.

**A generator reads nothing but the answers.** The conformance kit runs it in an empty folder with no repository, so a generator that opens a file by itself fails there. The kit also runs the generator twice and compares the bytes. Until the kit exists, the empty folder is the only guard.

Example: a team's generator reads `azimuth/capabilities/money/payouts/intent.md` from disk instead of asking for it. The kit fails it, and the team changes it to ask for the Requirements of `money/payouts`.

### Slots

**A generator may name slots, which an agent writes.** A slot has an id, its inputs, which are questions of the read log, its instructions for the agent, and `max_lines`. The generator owns everything outside the slots. No generator calls an LLM, and CI never writes a slot. `azimuth view build` writes the markers of a slot that nobody has written yet, with no text between them. When a generator stops naming a slot, `azimuth view build` removes the slot with its text and prints its id.

Example: `container-map` names the slot `responsibility/worker`. Its inputs are the Requirements rooted in `worker` and the README of each of their capabilities. Its instructions ask for two lines on what `worker` does for the product.

**The developer's agent writes a slot in its own session, as it does a review.** `azimuth view brief <view> <slot>` prints what the agent needs: the instructions, the answers of the slot's inputs, the text around the slot, `max_lines`, and what changed since the last record. `azimuth view record <view> <slot> --writer <name>` takes the text on standard input. An agent adds `--model` and `--effort`, as for a review.

Example: an agent runs `azimuth view brief container-map responsibility/worker`, writes two lines, and pipes them into `azimuth view record container-map responsibility/worker --writer agent-1 --model <model> --effort high`.

**`azimuth view record` checks the text before it writes it.** Every name in code format must name something in the answers of the slot's inputs: a component, a side, a Requirement id, a unit, a resource, a term or a file. The text must fit in `max_lines`. A name that names nothing, or a text that is too long, makes the command refuse, and the command names the problem.

Example: the text says that `worker` calls `ledger`. No answer holds `ledger`, so the command refuses and names `ledger`.

The cost. The check finds invented names and misses a wrong relation between real names. A name written without code format escapes it, so the shipped instructions ask for code format on every name.

**The slot's text stands in the committed view file between two markers, and a record says who wrote it.** The opening marker holds the digest of the slot's inputs and the digest of its text. The record has the format `view-slot-1` and holds the view, the slot, the writer, the model, the effort and both digests. It goes to the outbox, the store and the server, as a review round does.

Example:

```markdown
<!-- azimuth slot responsibility/worker inputs view-1:c41d… text text-1:a8f2… -->
`worker` sends approved payouts to `bank` and sends again a payout that the bank did not answer.
<!-- azimuth slot end -->
```

**A slot is in one of five states.**

| State | When |
| --- | --- |
| pending | nobody has written it |
| current | the answers of its inputs give the digest in its marker, and its text gives the text digest |
| stale | an answer of its inputs changed |
| edited | its text differs from the text digest in its marker |
| unknown | an answer cannot be computed, for example because a graph builder failed or a checkout is missing |

**An edit of a generator's instructions leaves its slots current.** Better guidance does not make a text that is already written wrong. Example: the team rewrites the instructions for `responsibility/<component>`. The slot `responsibility/worker` stays current until a Requirement rooted in `worker` changes.

**A slot is reviewed with the review kind `view-grounding`, which the default process ships.** Its subject is one slot, and its parts are the slot's text and its inputs, each with a digest. The reviewer is an agent in a fresh session that did not write the slot, or a person. The kind asks four questions.

1. Does each sentence follow from the inputs?
2. Does the text state a call, a dependency or a flow that the inputs do not hold?
3. Does it give a reason that no `Reason:` line and no choice gives?
4. Does it repeat what the generated part already shows?

`azimuth view review brief <view> <slot>` prints the slot's text, its inputs and the four questions. `azimuth view review record <view> <slot> --reviewer <name>` takes the findings as JSON on standard input, as `azimuth review record` does, and writes a round of the format `review-1` whose kind is `view-grounding` and whose subject is the slot. A slot's review is `none`, `current` or `stale`, and it goes stale when the slot's text or inputs change. `azimuth view review record` refuses a pending slot, because it has no text to judge, and names `azimuth view brief`. No gate waits for it by default. A project may make the merge gate wait for it once the server rung holds the gate.

Example: the slot `actors` of `context` says that the finance team approves payouts by email. No input holds email, so the reviewer raises an issue under question 2.

### Where views stand

**Views are declared in `azimuth/views.toml`.** Each `[[view]]` has a `name` and a `generator`, and may have `output`, `blocks` and `params`. A built-in generator is written `builtin:<name>`. A team's generator is a path in the repository. `views.toml` is class A, as is every file in `azimuth/views/`, because a view judges nothing.

```toml
[[view]]
name = "container-map"
generator = "builtin:container-map"
output = "azimuth/views/container-map.md"
blocks = true

[[view]]
name = "payout-lifecycle"
generator = "tools/views/payout-lifecycle"
output = "azimuth/views/payout-lifecycle.md"
params = { capability = "money/payouts" }
```

**A view with `output` is committed, and its read log stands beside it.** The output is a file in `azimuth/views/`. The read log is the file with the same name and the extension `.reads`, and only `azimuth view build` and `azimuth view record` write it. A view with no `output` is computed on demand into `.azimuth/views/`, which git ignores.

Example: `azimuth view build container-map` writes `azimuth/views/container-map.md` and `azimuth/views/container-map.reads`.

**A view that reads status, evidence or measurements is never committed.** Status depends on the machine that computes it, and measurements have their own access rules. The core sees such questions in the read log, and `azimuth view build` refuses an `output` for that view.

Example: a view of the Checks owed on this machine has no `output`, and `azimuth view build` writes it to `.azimuth/views/owed-checks.md`.

**A generated part starts with a digest line.** The line names the view and holds the inputs digest, the method digest and the digest of the generated text.

```markdown
<!-- azimuth view container-map inputs view-1:5c1e… method view-1:e8a1… text text-1:77b0… -->
```

**A generated part edited by hand is shown as edited, and lint warns.** The warning names the file and the way out: `azimuth view build <view>` writes the generated part again, and a text that a person wants to keep goes into a slot or a README. A view declared `blocks = true` stops the merge when its generated part is edited or stale. A slot never stops the merge, because only an agent can write it again.

Example: `container-map` declares `blocks = true`. An agent adds a route from `worker` to `api` and does not build the view. `azimuth view check` fails in CI. The agent runs `azimuth view build container-map`, and the check passes.

**A view reads the other checkouts of the project through `.azimuth/checkouts.toml`.** Where a checkout is missing, its answers are unknown, and so is the state of the view.

Example: `container-map` asks for the links of `payouts-cli`. On a machine with no checkout of `payouts-cli`, `azimuth view list` shows `container-map` as unknown and names the missing checkout.

**A capability's or a mechanism's `README.md` is a view that a person writes.** It has no generator, see The README of a capability.

### The commands of views

| Command | Does |
| --- | --- |
| `azimuth view build [<view>...]` | runs the generators and writes the generated parts, their read logs, and the parts that READMEs embed. It never touches the text of a slot |
| `azimuth view list` | shows each view with the state of its generated part, `current`, `stale`, `edited` or `unknown`, and the state of each slot. Each line ends with the command that fixes it. `--json` prints `views-1` |
| `azimuth view check` | replays the read log of each view and each slot and compares the digests, and compares each generated part with the text digest of its digest line. It runs no generator and writes nothing. It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown. For unknown it names what it could not read |
| `azimuth view brief <view> <slot>` | prints what an agent needs to write a slot |
| `azimuth view record <view> <slot>` | takes the slot's text on standard input, checks it, writes it between the slot's markers and writes a `view-slot-1` record |
| `azimuth view review brief <view> <slot>` | prints what a reviewer needs to review a slot with the kind `view-grounding` |
| `azimuth view review record <view> <slot>` | records one round of one reviewer of a slot, with its findings on standard input |

**The commit lane runs `azimuth view check` after lint,** so a CI job stays one command.

**`azimuth status` prints one quiet line for views,** such as "views: 1 stale, 2 slots pending". The line appears only when a view, a slot or a README needs action, and it counts READMEs apart, such as "views: 1 stale; READMEs: 2 stale". The line never changes the exit status. `status-2` gains `views` with the same counts.

Example: after a change adds a route, `azimuth status` prints "views: 1 stale". `azimuth view list` names `container-map` and the command `azimuth view build container-map`.

### Built-in views

**Azimuth ships seven views.** A project declares the ones it wants in `views.toml`, and `azimuth init` declares none.

| View | What it shows | What it reads | Slots |
| --- | --- | --- | --- |
| `container-map` | the components with their sides, and the links between them counted by kind, as a Mermaid diagram. It prints what it cannot draw: unread calls and areas with no structure profile | the components of the project file, the `link` rows | optional: `responsibility/<component>`, one or two lines on what each component is for |
| `reasons`, the index of reasons | the `Reason:` lines of every Requirement, every choice with its reason and its `Rejected:` lines, and every structure rule with its `says`, by capability, mechanism and area. It marks each unguarded choice. It is the project's index of architecture decisions | the model and the structure profiles | none |
| `capability-map` | the tree of capabilities and mechanisms, with the ids and titles of their Requirements, the counts of Scenarios and Checks, the `Mechanism:` lines and the uses of patterns | the model | none |
| `traceability` | for each Requirement its Scenarios, their Checks with their suites and marked tests, and the declarations `Checks:`, `Review:` and `Focus:` | the model and the markers | none |
| `rules` | for each area its structure rules with `says`, `level` and `applies_to`, its managed folders, and the core rules by role | the structure profiles | none |
| `resource-map` | each resource with its kind and area, the units that define it, the units that use it, and the `Resource:` lines that name it | the `resource` rows and `realization.md` | none |
| `context` | who uses the system and what lies outside it. The generated part draws the external components and the outside ends of links, and an agent writes the words | the project file, the `link` rows and the texts of Requirements | `actors` and `outside-systems`, reviewed with `view-grounding` |

Example: `reasons` of `payouts` lists `payout-above-the-limit-is-refused` with its `Reason:` line, and under `limit-cache` the choice to keep limits in memory for a minute, with its reason.

**`context` is the example of a view that an agent writes.** It shows slots, the brief, the check in `azimuth view record` and the review on the view where invention is most likely. A team copies its form for its own views.

Later: views that read status, evidence or measurements, a page for each view on the server, and the change page showing how each committed view changes.

## Capabilities

**A capability is a folder under `azimuth/capabilities/`, at any depth.** The tree is organized by what the system does. It does not follow areas, which are declared ownership of code. A capability's Requirements may have roots in several areas.

| In a capability folder | Content |
| --- | --- |
| `README.md` | The explanation of this capability |
| `intent.md` | Its terms and its own Requirements |
| `realization.md` | Its shared part, then an entry per Requirement |
| Child folders | Nested capabilities |

All of them are optional. A parent may hold Requirements of its own, which is the home for a rule that spans its children. A parent may also hold none and only group its children.

**A capability folder may also hold `verification.md`, where its Checks are declared.** It lists, per Scenario, the Checks: id, claim, `Suite:`, and `Reuse:` with its reason when present. It also holds the declarations of required evidence, with `Focus:`. Nothing else goes in: no walk through the tests and no behavior said again.

**Each file has exactly one guard.**

| File | Says | Guarded by | Needed when |
| --- | --- | --- | --- |
| `intent.md` | what must hold | the approval of a person | the capability has Requirements |
| `realization.md` | roots and choices | the review, when one is required | a Requirement's review is required, or a Requirement keeps a choice |
| `verification.md` | what each Check claims, and which evidence is required | the review, when one is required | a Scenario has a Check, or evidence is required |
| `README.md` | the explanation | a staleness mark, as a view that a person writes | never |

**Why a Check is not declared inside the Requirement.** An approval is keyed by the Requirement's content. If a Check's claim were part of it, every Check that an agent adds or splits would make the approval of a person owed again. A Check is how a Scenario is proven. It is not what must hold.

**Evidence is required by two declarations in `verification.md`: `Checks: required` and `Review: required`.** A declaration stands at the top of a capability, above the first Requirement heading, or under one Requirement. One at the top applies to every Requirement of the capability and of the capabilities nested in it, and a nested capability cannot turn it off. A mechanism does the same, see Mechanisms.

| Declaration | What it requires |
| --- | --- |
| `Checks: required` | a Check for each Scenario. A Scenario with no Check is a lint finding |
| `Review: required` | the review of the Requirement. A review that a declaration requires and that has no current record is owed |

**`Focus:` is optional and stands under `Review: required`.** It adds a question to the review and never replaces the questions of the review. The `Review: required` may stand under the Requirement, at the top of its capability or of a capability above, or come from its pattern. Two `Focus:` lines add two questions, and the review answers each. A `Focus:` above the first Requirement heading is a reading error, because a question belongs to one Requirement. Example: `payouts/verification.md` has `Review: required` at its top, and `Focus: can a support agent approve a payout by any other path?` under `payout-is-approved-only-by-finance`.

**`Review: required, <n> reviewers` asks for n reviewers.** With no count, one reviewer is enough. Example: `Review: required, 2 reviewers`.

**The default is "not required", and no value says it.** `verification.md` is optional. A capability with only a review keeps a `verification.md` with the declaration and no Checks. Every line that names what a review watches stands in `realization.md`.

**Removing or loosening a declaration makes the change class D.** Lowering the count of reviewers loosens the declaration. Example: an agent changes `Review: required, 2 reviewers` to `Review: required`, and the change is class D. Example: an agent deletes a `verification.md` that holds `Checks: required`, and a person sees the change as class D.

Example: `payouts/verification.md` starts so.

```text
Checks: required

### Requirement: payout-is-approved-only-by-finance
Review: required
Focus: can a support agent approve a payout by any other path?
```

**A Requirement may have Checks and no `Review: required`.** The Checks run and pass, nobody reviews whether they are adequate, and status reads "not reviewed". This is the fast path.

**The cost.** A Scenario and its Checks sit in two files. A reader who wants to know how a Scenario is proven opens the second file, runs `azimuth requirement show`, or reads the view `traceability`.

Example: `intent.md` has the Scenario "a user without the finance role gets 404 on the approvals page". `verification.md` has one line under that Scenario id: a Check and its claim. An agent adds a second Check for a signed-out visitor by editing only `verification.md` and the test file. No approval is owed.

**A Requirement id is unique in the whole project and does not contain the capability path.** Moving a capability is a rename of a folder, and no Requirement gets a new identity.

**A Check id is unique in the whole project too. A Scenario id is unique within its Requirement.** Each id is unique as far as something names it with nothing around it.

| Id of a | Unique within | Because |
| --- | --- | --- |
| Requirement | the project | commands, the other two files, records and URLs name it with nothing around it |
| Check | the project | a marker in test code holds only the Check id, and results are keyed by it |
| Scenario | its Requirement | nothing ever names a Scenario without its Requirement |

The identity of a Scenario is the pair of Requirement id and Scenario id. The pair does not contain the capability path either. In `verification.md` a Scenario heading therefore stands under its Requirement heading. A Scenario heading with no Requirement heading above it is a reading error.

Scenario names repeat by nature, and a rule for the whole project would force a prefix on every one. It would also break merges that neither side can see: two branches each add a Scenario with the same plain name in different capabilities, and the merged tree has a reading error.

The cost. A Scenario and its Check cannot always share an id. Where two Scenarios share a name, their Check ids must still differ, so the Check id carries the context that the Scenario id leaves out.

Example: two Requirements each have a Scenario `signed-out-visitor-is-refused`. Both are valid. Their Checks are `overview-refuses-signed-out-visitor` and `import-refuses-signed-out-visitor`, because a marker names a Check with nothing else beside it.

### The README of a capability

**A capability's `README.md` is its explanation.** It says what the capability is for, shows the main flow across its Requirements, and says how it relates to its neighbours. It holds no claims and no lists that can be derived.

**It describes the shape of its own capability only:** its own Requirement ids and titles, its own root names and its direct children.

| Change in the capability | README |
| --- | --- |
| A Requirement is added, removed or renamed | Stale |
| A root is added or removed | Stale |
| A direct child capability is added or removed | Stale |
| The wording of a Scenario changes | Still current |
| Code inside a root changes | Still current |
| Anything changes deeper in the tree | Still current |

**The README is a view that a person writes.** It has no generator. Its inputs are its shape: the Requirement ids and titles, the root names and the direct children that the table above names. A digest line at its top holds the digest of those inputs, written `<!-- azimuth readme inputs view-1:<hex> -->`. `azimuth view list` shows the README stale when its shape no longer gives that digest, and pending when it has no digest line. A pending README is shown by `azimuth view list` and not counted by `azimuth status`. After a writer has read the README against the new shape and fixed it, `azimuth view record readme:<path>` writes the new digest line and a `view-slot-1` record with no slot and no text digest. `<path>` is the folder of the README under `azimuth/`, such as `capabilities/money/payouts/sending` or `mechanisms/limit-cache`. For a README the command reads no standard input, because the README is its own text. The reviewing agent of the increment that changed the shape looks at a stale README. It is shown and never blocks. Its size is about one screen, and the reviewer enforces that.

Example: a change adds the Requirement `payout-is-sent-at-once` to `money/payouts/sending`, so its README goes stale. The agent adds one sentence about instant payouts and runs `azimuth view record readme:capabilities/money/payouts/sending --writer agent-1`. The README is current again.

**A README may embed a generated view.** It holds the line `<!-- azimuth embed <view> inputs view-1:<hex> text text-1:<hex> -->` and, below it, the line `<!-- azimuth embed end -->`. `azimuth view build` writes the generated part of that view between the two lines. It runs the view's generator for that and never copies the view's own file. A view that a README embeds has an `output`, and the embedded part is replayed with the read log in that view's `.reads` file. An embed of a view with no `output` is a lint finding at the embed line, and `azimuth view build` leaves that embed as it is and names it. That finding stops the merge, because nobody could ever tell whether the embedded part is current. The embedded part follows the rules of a generated part, so an edit by hand shows as edited.

Example: the README of `money/payouts` embeds `capability-map`. A new child capability changes the embedded part at the next `azimuth view build`, and it also makes the README's own digest line stale.

**A mechanism's README is the same kind of view.** Its shape is the shape of its mechanism.

### Terms and shared choices

**Terms are claims.** They sit at the top of `intent.md` and are inherited by the capabilities below. A child may not define a term again, which is a lint finding.

**A term makes nothing stale through inheritance.** Staleness follows the content that changed. Its effect on other content is a question for the review of that change.

- **A term is a block with its own approval.** When it changes, only that approval is owed. The reviewing agent answers one fixed question: which Requirements use this term, and does each still say what was intended?
- **A tool lists the Requirements whose text contains the term.** It is a reading aid and plays no part in validity.

**The cost.** If the reviewer misses a Requirement, its meaning has shifted while its approval still shows as current. A cascade that people ignore protects less than one review that someone reads.

**A term arrives together with approvals.** Its own approval is what makes a term a unit. A definition written once is something a paragraph of prose gives too. Until approvals exist, a definition is plain prose above the first Requirement in `intent.md`. Lint reads it as prose and knows no `Term`. A change to it is class D, because of the file it sits in. The written form of a term is decided when approvals are built.

The cost. Until then a changed definition is one more line in a diff, and nothing tells the person at merge which Requirements lean on it.

Example: the planned model of the payouts product has `money/payouts/approvals`, `money/payouts/sending`, `money/payouts/imports` and `money/partners/api-keys`. A fourth capability under `money/payouts` makes the README of `money/payouts` stale and leaves the README of `money` current.

**A `realization.md` may open with a shared part, before the entries of its Requirements.** A choice in the shared part applies to every Requirement of the file, and to every Requirement of the capabilities or mechanisms nested in it. A choice in an entry applies only to its Requirement. A choice needs no approval of its own. When a choice changes, the review of every Requirement it applies to goes stale, because that review asks whether the code follows each choice.

Example: `azimuth/capabilities/payouts/realization.md` opens with "- Choice: every payout slice reads limits from the database, not from configuration", with its reason. It applies to every Requirement under `payouts/`, including the child capability `payouts/approvals/`. When the team changes it, every review under `payouts/` goes stale.

## Mechanisms

**A mechanism holds Requirements that components of the system rely on.** The units that keep them may be code or configuration, wherever they live, such as a network policy in the deployment repository or a housekeeping script that a cron job runs. The system is every component the project declares, external ones included. For example, the project declares a component `postgres` that holds the area `payouts-db`, so a mechanism may promise something about it, such as "a payout row is never deleted, only marked void".

**A Requirement in a capability is product intent. A Requirement in a mechanism is engineering intent.** Product intent speaks for somebody outside the system, as they meet it. Engineering intent speaks for the components of the system, or for other intent that names the mechanism. The two words name where a Requirement stands, not two kinds of element. Operators, marketing and sales are roles of product intent. Example: "a partner sees why a payout was refused" is product intent. "A changed payout limit is used within a minute" is engineering intent.

**A mechanism is a folder `azimuth/mechanisms/<name>/`, with the same files as a capability.** Everything said of a Requirement holds for one in a mechanism too: conditions, declarations, status, ids and lint.

| In a mechanism folder | Content |
| --- | --- |
| `README.md` | The explanation of this mechanism |
| `intent.md` | It opens with `# Mechanism: <name>` and its purpose in prose. Its terms and its Requirements follow |
| `realization.md` | It opens with `# Mechanism: <name>`. A shared part follows, which a mechanism always has, then an optional entry per Requirement |
| `verification.md` | Its Checks, and at the top any declaration for the whole mechanism |
| Child folders | Nested mechanisms |

Example: the `api` area of a payouts project has no structure profile. `azimuth/mechanisms/limit-cache/realization.md` reads:

```text
# Mechanism: limit-cache
Unit: file src/Limits/CachedLimits.cs, in api
Mechanism: cache-fallback

- Choice: each instance of the API keeps the limits in its own memory for a minute.
  A minute of an old limit is within the promise, and a shared lock would cost a round trip on every payout.

### Requirement: a-changed-limit-is-used-within-a-minute
Resource: table limits, in payouts-db
```

**Mechanisms nest exactly as capabilities do.** A declaration made for a mechanism applies to every Requirement of that mechanism and of the mechanisms nested in it, and a nested mechanism cannot turn it off.

**A mechanism exists only for a promise worth its own evidence.** Using one is a `Mechanism:` line, with a choice where needed, in the user's realization. No mechanism is made per service only to prove wiring: the review guards the wiring, and an enforced structure rule where wanted. Hard cases are proven once, under the shared mechanism. Example: every payout slice reads limits through `limit-cache`. The case where the cache is down is a Scenario of `limit-cache`, proven once, and no mechanism says only that one slice is wired to it.

**A mechanism is never made to hold a decision.** A mechanism has Requirements of its own, with Scenarios and evidence. A decision with no Requirement of its own is a choice of the Requirement whose property it secures, see What `realization.md` holds. Example: a mechanism `use-postgres` with no Requirement and no use would hold one choice and prove nothing. The choice belongs to `payout-is-never-sent-twice`.

**A Requirement names a mechanism it relies on with a `Mechanism:` line.** The line stands in the Requirement's entry or in the realization of a mechanism, so lines may chain. They must not form a cycle. Where a structure profile exists, lint holds each line against the graph. A mechanism line has no effect on the status of the Requirement that holds it.

**A `Mechanism:` line is borne out when the entry's owned code reaches a unit that the mechanism's realization names.** It reaches it by a reference, by a link, or because the unit is global code of the same component. Global code of a library area counts as global code of each component that reaches the library. Where no structure profile reads the units of the mechanism, lint leaves the line to the reviewer. Example: the entry of `payout-is-approved-only-by-finance` says `Mechanism: approval-policy`, but no code of `Payouts/ApprovePayout` references `ApprovalPolicy`, and the policy is not global. Lint reports the line.

**A `Mechanism:` line watches the mechanism's Requirements and Scenarios.** When one of them changes, the review of the Requirement that names the mechanism goes stale. When the mechanism's own review is stale, the evidence of every Requirement that names the mechanism carries the mark "its mechanism's review is stale". The mark does not change status, and the Requirement's own review stays current. Example: somebody edits `CachedLimits.cs`. The review of `limit-cache` goes stale. The review of `payout-above-the-limit-is-refused` stays current, and its evidence carries the mark.

**A mechanism has no status of its own.** Its Requirements have it, so a person sees which promise of a mechanism is broken or unproven. Example: the Requirement about a cache that is down is unproven, and the one about a changed limit is proven.

**A mechanism may state the metric it produces as a resource in its realization,** and as a Requirement when an alert depends on the metric's exact meaning. Example: `limit-cache` names the metric of its cache misses as a resource.

**A Check of a mechanism is an ordinary Check.** The core does not define deferring a failed Check; that is left to the server.

**A Requirement proven by reading files, such as rendered manifests or policy files, gets an ordinary Check** in a suite of the tool that tests those files, such as helm-unittest or kyverno test. The command adapter is the fallback for a tool with no adapter yet. Enforcement does not take its place. Example: a Requirement says that only `api` may reach `postgres`, and its Check is a kyverno test of the network policy.

## Patterns

**A pattern is a Requirement that several capabilities keep, written once.** A person approves the promise once, and each capability that keeps it writes only what is its own. A pattern has no evidence of its own: each capability that uses it proves it through its own Checks.

### The folder of a pattern

**A pattern is a folder under `azimuth/patterns/`.** It holds the three files of a capability and may hold a `README.md`. Folders may nest, and they only organize. A pattern's name is its last folder name and is unique in the project, so moving a folder renames nothing, as with a Requirement id.

| File | Holds | Why |
| --- | --- | --- |
| `intent.md` | its terms, then one Requirement with its Scenarios | a term only names what a use fills in, and every promise stands in the statement or a Scenario. A promise inside a term would be replaced by a use's filling, and nobody would see it go |
| `verification.md` | the headings again, the declarations of the pattern's Requirement, and under each Scenario heading its claim as plain prose, with no Check id and no suite | a Check id is unique in the project, because a marker holds only the id, and a pattern does not know the project's suites |
| `realization.md` | the Requirement heading, its roots and its choices | only choices that are true for every use. A `Mechanism:` line names the shared mechanism, when the project has one, and it is reviewed once, at the mechanism |
| `README.md` | the explanation | as for a capability: what the pattern is for, when to use it and when not, where it came from, and its neighbours. It never lists the uses, because they are derived |

**Only `intent.md` makes a folder a pattern.** A folder without one only organizes. A pattern with no `verification.md`, or with no claim under one of its Scenarios, gives that Scenario no claim, so each use writes a Check with prose of its own there. A pattern needs `realization.md` only when its Requirement's review is required, as a capability does.

**`Term:` is a declaration in a pattern.** A line `Term: <word>. <definition>` names something a use fills in. Lint reads it, because a filling with no term to match means nothing. In a capability a term stays prose until approvals exist.

**A term is marked in italics wherever the pattern's text uses it, as `*limit*`.** The marked words match a term exactly. The assembled Requirement puts the use's filling in parentheses after the first marked use of each term in the statement, in each Scenario and in each claim. A word left unmarked is prose, even when it spells a term. A mark in a claim gets its filling like any other, but a term that only claims mark is still a lint finding: a term names what a use fills into the promise, and a claim is not the promise.

Example: the pattern `rate-limiting` says "A *caller* may make up to the *limit* of requests in any *window*." For the use `payout-creation-is-rate-limited` the statement reads "A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute)."

The cost. In a pattern, italics mean a term and nothing else. A term is used in the form it is declared, so a sentence that needs "callers" is written again around "caller".

**Every use takes the whole pattern. Where uses differ, the pattern splits.** Today a pattern is one Requirement.

Example: a bulkhead promised both that a stuck dependency slows nothing else and that a request beyond the share is refused at once. The bank gateway queues its payouts instead of refusing them, so it could not take the whole. The pattern became two: `bulkhead` and `fast-refusal`.

Open: a pattern of several Requirements that every use takes together. Its use would fill the terms once and name each Requirement in `Pattern:`. Nothing has needed it yet, and adding it later changes no existing use.

### A use

**A use is a Requirement in a capability or a mechanism that names a pattern.** Under its heading stand `Pattern: <name>`, a line `Fill: <term>. <what it is here>` for each term of the pattern, the use's own prose, its declarations and its own Scenarios. `Fill:` is a declaration, so it reads the same wherever it stands under the heading.

```markdown
### Requirement: payout-creation-is-rate-limited
Pattern: rate-limiting
Fill: caller. a partner, known by its API key
Fill: limit. 100 payout creations
Fill: window. one minute
Fill: refusal. 429 with a `Retry-After` header in whole seconds

#### Scenario: replayed-creation-is-counted
A partner sends a creation again with the same idempotency key. The replay counts toward the limit like any request, although it creates nothing.
```

**A use only adds.** It may add prose and Scenarios. It never removes, replaces or rewords one of the pattern's. A use that needs one gone shows that the pattern holds two promises, or that the capability is not a use of it.

**A pattern's Requirement holds its `Reason:` lines in the pattern's `intent.md`, and every use takes them.** A use may add `Reason:` lines of its own. Lint reads the assembled Requirement, so a use whose pattern gives a reason needs none of its own. A pattern's own Requirement needs a `Reason:` line, as every Requirement does.

Example: the pattern `rate-limiting` says `Reason: one caller must not slow every other caller.` The use `payout-creation-is-rate-limited` adds `Reason: the partner contract promises 100 creations a minute.`

**Each Scenario of the pattern gets a Check of the use's own,** with its own id and its own `Suite:`. A Check with no prose takes the pattern's claim. A Check with prose claims its prose. Markers name the use's Check ids, so a Requirement that becomes a use keeps the markers of its tests.

```markdown
### Requirement: payout-creation-is-rate-limited
Review: required

#### Scenario: request-at-the-limit-is-served
- Check: create-payout-at-the-limit-is-served
  Suite: api-tests
```

**A pattern's claim names no door.** It says what the test shows. The door of a use's Check that takes it is the one its suite's `about` says, and `azimuth check show` prints that `about` above the claim. This is the one exception to the rule that the claim of each Check says through which door it looks. A use that shows a Scenario at a second door adds a second Check with prose of its own.

The cost. A suite with no `about` leaves such a Check with no door said, so lint names it.

**The use's `realization.md` names its own wiring as roots, and holds its own choices.** Removing the line of code that applies the shared mechanism must make the use's review stale, so the wiring is a root of the use. A `Mechanism:` line names the mechanism itself.

The cost. A person who opens the use's `intent.md` sees the fillings without the sentences they belong to. `azimuth requirement show` prints them together.

### How the core reads a use

**The core assembles each use into one Requirement:** the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks. Lint, run, status and the reading commands read that one Requirement. Nothing assembled is written to the tree.

Example: `azimuth requirement show payout-creation-is-rate-limited` prints "A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute)." A term is followed by its filling and never replaced by it, so the sentence stays the pattern's.

**A pattern is an entry of its own in status and in the change diff, and it has no evidence.** It shows its approval, its review and the state of each use. It never shows "proven": evidence is a Check that passed through a door of the system, and a pattern has no door. Totals count Scenarios per use, never the pattern's. A pattern that no capability uses is shown as used by nothing, so it never reads as a promise.

**Until approvals and reviews exist, status names a pattern for two reasons only.** A pattern whose Requirement's review is required is shown with that review owed, and the reason says "this version records no reviews", as for a capability's Requirement. A pattern that no capability uses is shown as used by nothing. Under a pattern it names, status lists each use by its Requirement id with the state it gives that Requirement, and a use's owed Checks and gaps are named under the use, as for any Requirement.

Example: `rate-limiting` declares `Review: required`. Status names it with its review owed, then its two uses: `payout-creation-is-rate-limited`, proven, and `balance-read-is-rate-limited`, with a gap under `request-at-the-limit-is-served`.

### When a pattern changes

| What changes in the pattern | What is owed |
| --- | --- |
| A claim | the Checks under it in every use that take it, because a Check's claim is part of its fingerprint, and the review of every use |
| A Scenario | the review of every use. Its Checks are not owed for it, because a Scenario's text is not part of a Check's fingerprint, as in a capability |
| A claim, where a use's Check has prose of its own | that use's review. The Check is not owed, because its claim and its code did not change. `azimuth change diff` names it |
| Anything in `intent.md` | one approval, the pattern's own |
| A root or a choice | the pattern's own review. The reviews of the uses do not go stale |
| A term added, renamed or removed, or a Scenario removed or renamed | a lint finding in every use, until each use is brought in line |

**A Check with no prose has the pattern's claim, with each marked term followed by the use's filling, as the claim part of its fingerprint. A Check with prose has its prose alone.** So a changed filling owes each Check of the use whose claim marks that term. While the fingerprint is coarse, every file of the repository is an input of every Check, so any edit of a pattern makes every Check owed, as any other edit does. The parts still tell the reasons apart: a Check that takes a changed claim is owed with its claim part changed, and the others with the files that differ.

The cost. Until an input provider narrows the files, a pattern edit owes every Check, and the rows above that say a Check is not owed cannot be seen.

**One approval, as for a term.** The reviewing agent answers one fixed question for each use: does it still say what was intended? Twenty approvals for one edit would undo what the pattern saves.

**A pattern's own review has records like a Requirement's.** `azimuth review brief` and `azimuth review record` take the id of the pattern's Requirement. Example: a changed choice in the pattern `rate-limiting` owes its own review, and its reviewer records a round under that id.

**A use takes its pattern's `Checks:` and `Review:` declarations.** A use may raise them, such as asking for more reviewers, and may not lower them. A lower declaration in a use is a lint finding, because the pattern promises its rigor for every use. Example: the pattern asks `Review: required, 2 reviewers`, and a use that says `Review: required` is reported. The review of such a use still asks for the pattern's count, here two reviewers.

The cost. If the reviewer misses a use, that use's meaning has shifted while its approval still shows as current.

**A Scenario removed from a pattern is intent removed from every use,** unless the same change adds it to a use as that use's own. The lint finding for the Check left under it forces that choice in each use.

**A capability that becomes a use changes its intent.** Its approval is owed, because its text changed. Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. A Scenario of the pattern that the capability never had is a gap until its test exists.

### Patterns from elsewhere

**A team copies a published pattern into `azimuth/patterns/`, may rename and edit it, and owns it from then on.** There is no pin, no version and no update.

The approved intent of a project lives in its tree. A pinned pattern would change the intent of every use when the pin moved, with no line of the repository changed. A pinned package suits code that runs, such as an enforcer or an adapter, and not intent.

The cost. A fix the publisher makes reaches no team that does not notice it.

## Lint

`azimuth lint` answers one question: is the description consistent with itself and with the code? It runs no tests and needs no facilities.

**The name is "lint", not "validate".** Valid already means a verified pass with an equal fingerprint. A consistency command must not sound like a statement about results.

| Command | Question | Runs tests |
| --- | --- | --- |
| `azimuth lint` | Is the description consistent with itself and with the code? | No |
| `azimuth work next` | Which work is owed: Checks, reviews and approvals? | No |
| `azimuth run` | Do the owed Checks pass? | Yes |

### Findings

| Finding | What is compared |
| --- | --- |
| A Check with no marked test | The model with the markers in source |
| A Check with marked tests in two suites | The model with the markers in source |
| A marker that names an unknown Check | The markers in source with the model |
| A line whose first word is one or two letters away from a declaration word | The model files with the declaration words |
| A Requirement with no `Reason:` line, or a `Reason:` line under a Scenario heading | `intent.md` alone, and for a use the assembled Requirement |
| A root that matches nothing | `realization.md` with the structure profile's units |
| Roots that disagree with the operations of the Requirement's Checks | `realization.md` with the Checks' inputs |
| A Requirement that names roots and whose Checks' tests enter a component where it names none | `realization.md` with the needs and references of the Checks' tests |
| A Challenge that changes a file no selected Check depends on | The Challenge with the inputs of its Checks |
| A Check on a running system without `Reuse: for N days` or `never` | The declaration alone |
| A broken structure rule | The structure profile's static enforcers with the code |
| A reference to an operation from a unit that is neither a test nor global, reported by structure lint | The references with the structure profile's roles |
| A file that holds units of a code role and units of the role test or apparatus, reported by structure lint | The structure profile's units with their files |
| A marker that stands in a unit of a role other than test, reported by structure lint | The structure profile's units with the marker lines |
| A file in a managed folder that no kind claims, reported by structure lint | The files of the managed folders with the structure profile's kinds |
| A unit of the role operation, private or shared, in a managed folder, that no link or reference reaches and no suite loads, reported by structure lint | The structure profile's units with the links, the references, the implementations and each suite's `loads` |
| A link that a test reached and that no need finder read, reported by structure lint | The harness log with the needs that the finders read |
| Apparatus that nothing reaches and no suite loads, reported by structure lint | The structure profile's units with the references, the implementations and each suite's `loads` |
| A `[[reads]]` pattern that matches no file, reported by structure lint | The `[[reads]]` entry with the files |
| A `[[reads]]` reader that is no unit, reported by structure lint | The `[[reads]]` entry with the structure profile's units |
| An offer in an area of no component, reported by structure lint | The structure profile's offers with the components of `project.toml` |
| A unit of a code role that references a unit in an area of a component to which its own area does not belong, also from a library area, reported by structure lint | The references with the areas of each component of `project.toml` |
| A project that the AppHost starts and whose folder lies in a library area, reported by structure lint | The wiring of the AppHost with the library areas of `project.toml` |
| A `link` row of a need in a library area whose `from_component` does not declare its `from_side`, reported by structure lint | The `link` rows with the sides of each component of `project.toml` |
| A `loads` path that matches no file | The suite's `loads` with the files |
| A `Context:` naming an undeclared key, giving a value of the wrong type or outside its one-of list | The condition with `execution-context.toml` |
| Contradicting `Context:` lines on one heading, or a Scenario contradicting its Requirement | The conditions in `intent.md` |
| A key that begins another at a segment boundary, or a key listed for no component | `execution-context.toml` alone |
| An undeclared component in a key's `components` or a suite's `starts` | The declarations with `project.toml` |
| A key listed only for components that declare no `report`, whether or not a `Context:` line names it | `execution-context.toml` with `project.toml` |
| A Check whose condition has a key that no started component with a `report` is listed for | The condition, key declaration and suite's `starts` |
| A file of this repository under no mount of an area that names it, or a mount of an area of this repository that matches no file in it | The files of this repository with the areas in `project.toml` |
| A tracked file under `.azimuth/` | The tracked files of this repository alone |
| A generated part of a view that differs from its digest line, which an edit by hand does. It only warns, and names the file and `azimuth view build <view>` | The view's file with its digest lines |
| A `Pattern:` that names no pattern | The use with the folders of `azimuth/patterns/` |
| A term of the pattern that a use leaves unfilled, or a use's filling for a term the pattern does not have | The use's fillings with the pattern's `Term:` lines |
| A heading in a use's `verification.md` that its assembled Requirement does not have | The use's `verification.md` with the pattern and the use |
| A use whose `Checks:` or `Review:` declaration is lower than its pattern's | The use's `verification.md` with the pattern's |
| Two patterns with one name | The folders of `azimuth/patterns/` alone |
| A word marked in a pattern's `intent.md` or `verification.md` that names no term of it | The pattern's two files with its `Term:` lines |
| A term that the pattern's statement and Scenarios never mark | The pattern's `Term:` lines with its text |
| A Check with no prose in a use, whose suite has no `about` | The use's Checks with the suites in the project file |
| A line other than a choice in the shared part of a capability's `realization.md` | `realization.md` alone |
| A `Mechanism:` line that names no mechanism | `realization.md` with the folders of `azimuth/mechanisms/` |
| `Mechanism:` lines that form a cycle | The `realization.md` files alone |
| A `Mechanism:` line that the graph does not bear out, where a structure profile exists | `realization.md` with the graph |
| A Scenario with no Check, where `Checks: required` applies to its Requirement | `intent.md` with `verification.md` |
| A Requirement whose review is required and that has no root | The model alone |
| An entry whose review is required and that holds only `Mechanism:` lines | The entry with the Requirement's declaration |
| A `Unit:` line naming a unit that a named mechanism already names | The entry with the mechanism's `realization.md` |
| A Requirement whose review is required and that names a mechanism with no review of its own | The entry with the declarations of both |
| A `Link:` or `Resource:` line that names no real link or resource, where a structure profile reads the area and, for a published link kind, has a finder of that kind. A `Resource:` line is also held where a structure profile reads an area whose `resources` maps the line's kind to the line's area | `realization.md` with the graph |
| A link end that names a component or a component side that the project file does not declare | `realization.md` with `project.toml` |
| A component side that the structure profile reading the component does not publish | `project.toml` with the structure profile |
| A `file` or `folder` unit, in an area that a structure profile reads, for a file that a kind of the structure profile claims | `realization.md` with the structure profile's kinds |
| A `Unit:` line that names a unit of a structure profile's kind, or a `Kind:` line, in an area with no structure profile | `realization.md` with the structure profiles of the areas |
| A term that a child capability defines again, once approvals are built | The terms of a capability with those of the capabilities above it |
| A change that removes an anchor and does not deal with what is anchored there | The change with the anchors of its deferred issues and open remarks |
| A change name that already exists on the target branch, with a date in front of it or without | The change folders with those of the target branch |
| From increment 3 on, a copy in a change's `sources/` that differs from its origin, or a path in the Sources part of a proposal that names no file. Such a path is written in backticks, from the change folder. `sources/initiative.md` is not compared | The proposal and its snapshots with the files they name |
| A copy in the `sources/` of an open child initiative that differs from its origin in the initiative whose map names the child | The child's snapshots with those of its parent |
| A cycle of initiatives through the rows of their maps, also a row that names the initiative of its own map | The maps at the top of `azimuth/initiatives/` |
| Rows in two maps that name one child initiative | The maps at the top of `azimuth/initiatives/` |
| Rows in two maps that list one change | The maps at the top of `azimuth/initiatives/` |
| Later, a finished initiative whose map has a row with no change folder in the tree, or a row that names a child with no folder in `initiatives/finished/` | The maps in `initiatives/finished/` with the change folders and the initiative folders |

**A finding about an edited generated part of a view only warns.** It fails no lane. Its line in the text ends with `(warns only)`, as in structure lint, and each finding of `lint-1` gains `stops_merge`, which is `false` only for it. A view declared `blocks = true` stops the merge through `azimuth view check`, not through lint. Example: a person fixes a typo inside the generated table of `resource-map`. Lint prints the file, `(warns only)` and the command `azimuth view build resource-map`.

**An unreadable condition is a reading error; a readable condition that disagrees with declarations is lint.** `Context:` without exactly one `key=value` assignment, an invalid key spelling, an unfinished JSON string or malformed number is a reading error. An unknown key, a well-formed value of the wrong declared type, a one-of value not listed, and contradicting assignments are findings. Both running commands leave affected Checks owed with "context not applied" until their condition can be applied. Checks without the faulty condition can still run.

The cost. The local lane can start while lint names a contradiction elsewhere, but that contradiction can never produce a result.

Example: `Context: payouts.instant="true"` reads as a string but the key is boolean, so lint names the type mismatch. `Context: payouts.instant=true payouts.region="no"` is a reading error: two assignments need two lines.

**A Requirement whose review is required and that has no root is a finding.** The author asked for a review and gave the reviewer no place to start. It is compared in the model alone. An entry that holds only `Mechanism:` lines gets the finding for that case instead, because it says exactly what is wrong.

**A Requirement whose review is not required needs no roots and no `realization.md`.** That is the routine feature. It may still keep choices in its entry, with no roots, and those choices are unguarded. Its status reads "not reviewed", which blocks nothing. The declaration stands in `verification.md`, and removing or loosening it makes the change class D, so an agent cannot quietly lower the rigor.

A Scenario with no Check is not a lint finding, unless `Checks: required` applies to its Requirement. A Scenario with no Check is a gap when its Requirement has at least one Check, or a `Checks:` or `Review:` declaration, and status names it. A Requirement with neither is not assessed. This holds for a Scenario that a use takes from its pattern: adopting a pattern can leave gaps, and status names each one.

**Lint knows no language.** It compares the account with the markers it finds in source by each suite's marker form, and with the answers of the stack contracts that need no build.

**When it runs.** Agents run it after each edit of the account. It is the first step of the commit lane, and a finding that stops the merge blocks that lane.

**The commit lane contains lint, so a CI job is one command.**

| Command | What it does |
| --- | --- |
| `azimuth lint` | lint alone. Agents run it after each edit of the model, because it needs no build |
| `azimuth run` | the local lane. No lint, apart from stopping on a reading error |
| `azimuth run --lane commit` | lint first, then `azimuth view check`, then every Check. Fails on a finding that stops the merge, a view that fails `view check`, a failed Check or an owed Check |

The cost. Someone who reads the CI file sees one command and must know that it lints. The output of the lane names lint as its first step and `azimuth view check` as its second.

**The commit lane reads no stored result.** A known fail and a Check with `Reuse: never` run like any other. A Check with no marked test is owed with the reason `no result`.

**A reading error stops every command. A finding fails only lint and the commit lane.** A finding that only warns fails nothing. The two are told apart by one test: can the model still be read without guessing?

|  | A reading error | A finding |
| --- | --- | --- |
| What it is | the model cannot be read as written | the model reads fine and disagrees with the code or with itself |
| Examples | an id used twice where it must be unique, a wrong character in an id, `Reuse:` with no reason, a structure word with no id, an unknown key in the project file | a Check with no marked test, a marker that names an unknown Check, a heading in `verification.md` with an unknown id, a line that nearly spells a declaration word |
| `azimuth lint` | reports it and fails | reports it and fails |
| `azimuth run`, `azimuth check run`, the reading commands | print the same message, do nothing else, end with failure | work. The affected Check is shown with the state it has |
| The commit lane | stops there | runs every Check, and ends with failure |

Every command reads the model through the same reader, so a reading error has the same words everywhere. A status computed from a model that could not be read would be a guess: with one id in two capabilities, nobody can say which Requirement a marker's result belongs to. A finding must not stop a desk, because while an agent builds, a Check without its test is normal for a few minutes.

The cost. One reading error anywhere blinds every command for the whole project, including capabilities that are fine. The fix is one line, and the message names the place.

**Reading is strict where a guess would be needed.** Each of these is a reading error:

| File | Reading error |
| --- | --- |
| `azimuth/views.toml` | an unknown key, or a field of the wrong TOML type. Two views with one `name` or one `output`. A `builtin:` generator that Azimuth does not ship, or a team's generator whose path names no file. An `output` outside `azimuth/views/` |
| A structure profile | a rule without `level = "review"` that has two of `forbidden`, `required` and `allowed`, or none. A rule with `level = "review"` that has one of them, or `planted`. Text that is not TOML. An unknown key, selection form or value form. A missing required key. A field of the wrong TOML type. A `level` other than `warn` or `review`. An `edge` other than `defines` or `uses`. An `address` other than `path`, `glob` or `regex`. A role that is not one of the eight. `measuring = true` outside the role apparatus. `discovered_through` outside the roles operation and setup. Two rules with one id. A `[[fact]]` named `file_units`, `package`, `link` or `resource`. A `link_kinds` entry that is `route` or `message`. A path of `planted` or `reads` that leaves the repository. The same rule id in two files of one repository. An `include` path that names no file. Two kinds with one name in one structure profile, in one file or in two. Two facts with one name in one structure profile, in one file or in two. A key of the other form of a verdict, such as `column` beside `reference`. A selection with two forms, or a column with two value forms or two tests. A column in `where` or `column` that the fact does not have. A `fact` that names neither a declared fact nor a built-in fact. An `applies_to` that names a kind the structure profile does not have, a role other than the eight, or a folder that is not managed. `managed`, `[builder]` or `include` in a concern file |
| `intent.md` | a Scenario heading with no Requirement heading above it. A Scenario id used twice in one Requirement. A Requirement id used twice in the project |
| `verification.md` | `Checks:` with a value other than `required`. `Review:` with a value other than `required` or `required, <n> reviewers` with n of 2 or more; `Review: required, 1 reviewer` is one too. A Check that stands under no Scenario heading. A second `Reuse:` line on one Check. A Check id used twice in the project. A Check with no `Suite:` line, or with two. A `Suite:` that names no suite of the project file |
| `realization.md` | a `Search:` line in none of the three forms of Searches, such as `Search: ApprovePayout`. The message names the file and the line |
| A pattern and its uses | an `intent.md` in a pattern with no Requirement, or with two. A `- Check:` or `Suite:` line in a pattern's `verification.md`. A Requirement id of a pattern that is also the id of another Requirement in the project, in a capability, a mechanism or a pattern. Two `Pattern:` lines under one Requirement. A Check with no prose under a Scenario whose pattern gives it no claim. A Scenario of a use with the id of one of its pattern's Scenarios. A `verification.md` or `realization.md` in a folder under `azimuth/patterns/` with no `intent.md`. Two `Fill:` lines for one term under one Requirement |
| The project file | a missing required key. A suite that names an area no entry declares. An area that names no declared repository. A repository declared twice. The single table `[repository]`. A marker form that does not hold `<id>` exactly once. Two entries of one table with the same name. A suite path outside the repository. `mounts` in the project file. A field of a `[[suite]]` of the wrong TOML type, including `about` other than a string. A `resources` entry on an `[[area]]` that names an undeclared area |
| `azimuth/repository.toml` and the project file together | a project file in a repository that is not the model repository. A model repository with no project file. A `model_repository` that names no declared repository. `repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML. An area in a repository's `repository.toml` that the project file does not declare for that repository. An area that the project file declares for a repository, with no entry in its `repository.toml`. Two mounts of one repository that are the same or one inside the other. A suite whose `path` lies outside the mounts of its area. A `profile` that is not a text, or that names no file. An area with a `profile` that two components list |
| The model read from a checkout | a checkout whose `repository.toml` names another `model_repository`, or whose project file does not list this repository. An entry of `.azimuth/checkouts.toml` whose folder's `repository.toml` names another repository, or another model repository. The message names both. The status is 2 |
| The project file's components and `starts` | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| `execution-context.toml` | malformed TOML, an unknown field, an invalid dotted key, a missing `type` or `components`, an unknown type, `values` missing for `one of` or present for another type, an empty one-of list or repeated value after NFC normalization, or a field of the wrong TOML type. Intermediate tables hold only nested key tables |

When a Check with no `Suite:` has markers in exactly one suite, the message names that suite, so the line can be written from the message. With markers in no suite, the message says the Check has no marked test. With markers in several, it names each of them.

**A declaration that stands where it has no meaning is a reading error.** Each of these lines raises rigor or places evidence, so ignoring one would lower rigor or misplace evidence without a word. The message names the file and the place where the line belongs.

| Line | Where it has a meaning |
| --- | --- |
| `Reuse:` | under a Check in `verification.md` |
| `Suite:` | under a Check in `verification.md` |
| `Checks:`, `Review:` | in `verification.md`, above the first Requirement heading or under a Requirement |
| `Focus:` | under a Requirement in `verification.md` whose review is required by a `Review:` at any level |
| `Context:` | under a Requirement or Scenario in `intent.md` |
| `Pattern:` | under a Requirement in a capability's `intent.md` or a mechanism's |
| `Fill:` | under a Requirement in `intent.md` that has `Pattern:` |
| `Term:` | above the first heading of a pattern's `intent.md` |

Text above the first Requirement of a file stays prose, whatever it looks like. There are three exceptions: a `Term:` line in a pattern's `intent.md`, the lines `Checks:`, `Review:` and `Focus:` in `verification.md`, and the shared part of `realization.md`. Above the first Requirement heading of `verification.md`, a line whose first word is one or two letters away from `Checks`, `Review` or `Focus` is a lint finding as well, because a misspelled declaration there would leave every Requirement below it without the evidence it was meant to require. For example, `Reviw: required` at the top of `payouts/verification.md` is a lint finding, and not prose.

The cost. One misplaced line stops every command until it is fixed.

Example: an agent in `payouts` writes `Reuse: never, the probe reads the running cluster` under the Scenario in `intent.md`, and not under the Check. Without the rule lint is clean, the Check passes once on a developer's machine, and from then on it is kept.

Example: an agent copies a Requirement heading from one capability into another and forgets to change the id. `azimuth status` prints that the id is declared in two capabilities, with both paths, and nothing else. Had the agent only forgotten to mark a test, `azimuth status` would work and show that Check as having no marked test.

**What it does not do.**

- It does not report missing results. Owed Checks belong to `azimuth work next`.
- It does not report review obligations. They belong to owed work and to the merge gate.
- It resolves no tag links in product code and builds no manifests or worksets. None of them exist in this design.

Example: someone renames `Partners/ApiKeyOperations.cs`. The root of `api-keys-are-never-disclosed` now matches nothing, and `azimuth lint` reports it at once.

## Records and the server

The model says what should be true. Records say what somebody observed. A review is a record, the same kind of thing as a Check result: a judge instead of a test, with an actor, a content digest and an outcome.

| In the model (repository) | In records (server) |
| --- | --- |
| Requirements, Scenarios, terms | Check results |
| Choices that describe the code, roots | Reviews, their issues and disputes |
| Which reviews a Requirement declares, and by whom | Approvals, acceptances, overrules |
| Check declarations | Work records |

**Three kinds of things travel between a machine and the server.** Only one of them is called a record.

| Kind | What it is | Examples | Does it change |
| --- | --- | --- | --- |
| Record | a statement that somebody observed or decided something about named content | Check result, review, answer to an issue, approval, acceptance, overrule, deferral, grant, work record, commit record, build record, release record, view slot record | never. Its id is its own digest |
| Content | a copy of model parts, stored by digest | the Scenarios, terms, roots and Check declarations of a branch | never. The repository stays the source |
| Status | something computed from records and content | Requirement status, stability, "ready to merge", "contradicted" | recomputed, never used as input |

**A record has an actor, a time and a subject named by digest.** Content has none of these, because it is only a copy. Status has none of them either, because nobody stated it.

**Sync treats each kind differently.** Records go up and come down. Content goes up only, so the pages can show a change. Status is asked for and is never stored locally as truth.

**The word "event" is not used for records.** Anything a person or an agent states about a review, such as an answer to an issue or an overrule, is a record.

**A signed verdict is a record.** The deployment verdict is computed, so it is status. Once the server signs it and hands it out, that statement is a record with the server as its actor.

**Rigor is declared in the repository. Trust is set on the server.**

| In the repository | Only on the server |
| --- | --- |
| what must be true before a merge | who is trusted |
| Requirements, the reviews they declare, the review kinds of the project, Check declarations | grants, runner classes, people's roles |
| changed by a change, shown on the change page | changed by a person on a page, kept as a record |

**Owed work is computed from the rigor declarations.** There is no task graph, no instance and no state file, on a machine or on the server. The server receives the declarations as content and runs the same computation on its copy. Nobody edits a declaration on the server.

**Nothing that grants trust is a file in the tree.** An agent can edit any file in the tree.

Example: in a payouts project `payouts/verification.md` holds `Review: required` at the top. With no network, the CLI reads that from the working tree and lists the owed reviews. After a sync the server holds the same declarations as content and reaches the same answer.

**Records stay out of the model.** A file in the tree cannot prove who wrote it, and a review matters because of who made it. A person's decisions need the server anyway, so a copy in the tree would be a second source of truth.

**The server is the one source of truth for records.** There is no copy in the tree and no transport through the tree. Every environment that produces records reaches the server and holds a credential.

**From the second rung up, a team cannot work without the server.** The core alone works with the local store, for one developer or for a team that wants only local status. Once records are shared, the server is the same kind of dependency as the git host and CI.

**Local first.** Records are written locally and synced. A short outage does not stop the work. Agents keep working and the merge waits.

**A record's id is the digest of its content.** The same record synced twice stays one record. A record cannot be changed without changing its id.

**A record is a JSON file in one canonical form** (RFC 8785: sorted keys, no extra whitespace, one way to write numbers). The file's bytes are exactly that form, and the file name is the SHA-256 of those bytes. Anyone can verify a record with one standard tool, without knowing Azimuth's rules.

**Every record has the same outer fields.**

| Field | Meaning |
| --- | --- |
| Kind and schema version | which record this is |
| Actor | who states it |
| Time | when |
| Subjects | what it is about, each as a name and a digest that names its scheme |
| Body | depends on the kind |

The outer fields are written `format`, `actor`, `at`, `subjects` and `body`. Kind and schema version are one name, a word and a number, as in `result-1`.

**Three rules keep the digest equal everywhere.** A record holds no fractional numbers, only whole numbers and text. Large things such as logs and reports stay outside as separate files that the record names by digest. Only the CLI writes records: a reviewer agent hands its outcome to a command and never writes the file by hand.

**The cache keeps the same files, byte for byte.** When `azimuth sync` runs, the file moves from the outbox into the cache of the store. Folders give the lookup and the file name stays the digest.

Open: the signed deployment statement must be verified by outside tools. Claude's recommendation, not confirmed: export that one in the in-toto attestation format. The outer fields map onto it directly.

**An organization is the top level.** Identity, storage and roles start at the organization, above the project. This keeps a hosted instance for many teams possible without migrating records later.

**The hosted instance is `app.azimuth.sh`.** Each organization is a path under it. The landing page for the CLI and the install script live on `azimuth.sh`, on a separate origin.

**A team can run the server itself.** The server is published as an image, and the hosted instance runs the same image. A team's own server and the hosted one differ in who operates them, and in nothing that the CLI or a model can see. This holds until a feature of the hosted product is designed that a team's own server does not have. Two candidates are named as later: the shared evidence across organizations, and the hash chain over records.

**A region is an attribute of the organization.** It is not part of the address, so the identity of an organization never changes when its data moves. With one region nothing is built. A second region needs a directory of organizations and routing in front.

**The hostname is an identity.** It is written into credentials, page links and signed statements. It is chosen once.

Example: an instance moves from one host name to another at a reset. There is no alias for the old name. Release records written before the reset keep the old host as history.

### Work records

**A work record describes one unit of work. The work log is the collection of them.** The word "provenance" is kept for where an artifact came from. The word "attribution" is kept for linking a failure to the work that caused it.

**A work record has two parts with different rules.**

|  | The fact | The measurement |
| --- | --- | --- |
| Holds | session, runner credential, configuration, the task it answered, what it closed, digests per file | duration, token usage, the free label, the increment name, batch size |
| Stored in | Assurance | Work log |
| Read by | the rules for reviews, grants and taken tasks | the pages of the work log, and trial evidence |
| May affect a gate | yes | never |

**The Work log is optional.** A team that refuses to collect cost and time per person switches it off, and every gate still works. Access can also differ: many people may see who wrote a file, and few should see what each person's work cost.

**Every value a session reports about itself carries its basis:** reported by the harness, declared by the session, or unknown. A model name typed by an agent is weaker than one read by an adapter.

**One limit.** One `azimuth work update` writes into two capabilities, so the two parts can be out of step for a moment. No rule reads both.

Example: a Codex worker in `payouts` edits `ApiKeyOperations.cs`. The fact says: this session, model `gpt-6.1-sol` at high effort by the harness's report, answering a failed Check, digest d0 to d1. The measurement says how long it took and how many tokens it used. When a reviewer submits a review of that file, Assurance compares sessions and never looks at the tokens.

**Two things are fixed from the first day,** because history cannot be filled in later:

- What a piece of work was is computed by the core, not labelled by its author. See the table below.
- The configuration is complete: model, effort, guidance digest, harness and its version.

**The core computes what a piece of work was.** There is no list of work kinds, because any list is a prediction about other teams' processes.

| Fact on a work record | How the core knows |
| --- | --- |
| What the work produced | the content that changed between `begin` and `update`, by kind: intent, roots and choices, tests, product code, other files, nothing |
| What it answered | the task it was begun for: an owed review, a failed Check, an open issue, or none |
| What it closed | the review record or the answer it submitted, if any |

**The process adds one free label.** It is the step's own name, such as "brainstorming" or "task 3". It is shown in the work log and compared with nothing. There is no mapping and no declaration of names.

**The increment name is a second free text.** Whoever calls `azimuth work begin` may give it. It is optional. The step label says which step this was, and the increment name says which piece of the plan it served. The core treats both as labels only.

**Teams stay comparable through the computed facts.** "Work that produced product code in answer to a failed Check" means the same in every team, whatever the step was called.

**One limit.** Planning, exploring and coordinating all look the same to the core: work that produced nothing. Only the free label tells them apart, so their cost can be compared inside one team and not across teams.

**A work record is not a review record.** A process's own review of a task costs tokens, so it has a work record. It is evidence for nothing unless a declared review kind stands behind it.

Example: a team runs Superpowers on a change in `Payouts/`. The step labelled "task 3" is computed as work that produced product code and tests. The step labelled "task review" produced nothing and closed nothing. A review taken from `azimuth work next` closed a declared review.

**A work record lists what it changed, by digest.** At `begin` the CLI notes the digest of every tracked file, and at `update` it does so again. For each file that differs, the record stores the path, the digest before and the digest after. Nobody types this.

**Authorship is found by following the chain.** The digest of a file as it stands now is looked up among the "after" digests. That gives the record that produced this version. Its "before" digest leads to the previous record, and so on, back to the version on the target branch.

| What the chain looks like | Meaning |
| --- | --- |
| every step back to the target branch has a record | all authors of this change to the file are known |
| some version was produced by no record | a gap. The file shows as "author unknown" for that step |

**Every known author in the chain counts for the independence rule.** None of them may review that file's content.

**Three limits.**

- The grain is a file. A one-word fix makes its author an author of the whole file. That errs on the safe side for independence.
- Two sessions in one working tree get each other's edits, because their windows overlap. That is safe for independence and wrong for cost per session. One worktree per worker avoids it.
- A merge that combines both sides creates a new version. Outside a `begin` and an `update`, it is a gap.

Example: `ApiKeyOperations.cs` on a change branch in `payouts` goes from d0 on `main` to d1 by a worker (record d0 to d1), to d2 by a hand edit with no record, to d3 by a fixing agent (record d2 to d3). Looking up d3 finds the fixing agent's record. It starts from d2, and no record ends in d2. The authors are the worker, the fixing agent and one unknown.

Later: shared evidence about configurations across organizations on the hosted instance. Every new model release resets a team's trust in a configuration, and evidence from other organizations shortens that. It is opt-in per organization and shares aggregates, never records. A public rating of models is a by-product. Nothing is built for this now.

Example: suppose the `partners/api-keys` Requirements declare a person as reviewer and the review lived in a file next to the model. An agent that fixes `Digest` in `Partners/ApiKeyOperations.cs` could edit that file in the same commit. With the record in the server it cannot.

Later: a hash chain over records, only for the hosted server, when customers want to verify that the operator did not rewrite their history. A chain shows that a stored record was changed or removed. It does not stop a false record, and it needs an anchor outside the server. A team does not need it to trust its own install.

## The server

**The name is Azimuth Server.** In running text it is "the server". It is one install with three modules.

| Module | Holds | Reads |
| --- | --- | --- |
| Assurance | Run results, reviews, approvals, status, the deployment verdict, the pages where a person decides, the fact part of work records | nothing else |
| Work log | the measurement part of work records | Assurance, to attribute failures |
| Autonomy | grants and their suspension | both |

**Assurance never reads a measurement.** Status cannot depend on what the work cost or how long it took. It does depend on who did the work, through the fact part of a work record. Each module has its own storage and its own access roles. Splitting them into separate deployments stays possible.

**Failures go to the team's issue tracker.** The server reports a failure through an adapter. It keeps no queue of its own. The pool of agents belongs to the harness.

**No command is named after a module.** A person signs in to the server, not to a part of it.

### A person's decisions

**A person's decisions exist only as pages of the server.** Agents drive the CLI, so anything that must provably come from a person has no CLI command. This covers approving Scenarios, accepting, overruling or deferring an issue, and giving or revoking a grant.

| Decision | When | Can a grant remove it |
| --- | --- | --- |
| Approve Scenarios | owed from the first edit of a Requirement, required at merge | never |
| Accept the change | before merge | yes, per class of change |
| Accept the deployment | before the deployment tool applies it | yes, per environment |

**A change is accepted or rejected before merge.** Work happens on `main`. A change rejected at deployment would already be in `main`, with every later change stuck behind it. So the deployment decision covers only what appeared after merge: the built images, the scans and the Checks on the running system.

**An approval of Scenarios is keyed by the content of a Requirement.** It is owed from the first edit of a new or changed Requirement. Status shows it everywhere: in the CLI, on the change page and on the page of the Requirement.

**Only the merge gate waits for it.** No increment stops for a person. The person chooses the moment: before the code of a risky increment, or in one batch at the end of the change.

**The cost.** A person who approves late may reject Scenarios that code was already built on. That rework is the price of not stopping every increment.

**An early look by an agent reduces the cost.** A reviewing agent reads new Scenarios before any code is written. Its question: are the Scenarios clear, and do they say what was asked for, no less and no more? This look is not part of the core. It is a review kind that ships with the default process, declared as data like any further kind. It never stands in for the approval of a person.

**By rung.** On the server rung the approval is a record made on a page. On the core rung it is not recorded, and the person's merge on the git host stands for it.

Example: increment 2 of `instant-payouts` adds `removed-approver-cannot-approve` and `disabled-user-cannot-approve` to `approval-rights-end-when-revoked`. While building, the author adds `expired-right-cannot-approve`. The approval of that Requirement is owed from the first edit. The person may approve after the agent's look and before any code, or after increment 4 together with three other Requirements. The merge waits until they do.

**Approving Scenarios is a separate right on the server.** The project owner gives it to named people.

| Rule | Why |
| --- | --- |
| The right to approve Scenarios is separate from the right to accept a change | an analyst can approve intent without any power over code, grants or overrules |
| One person may hold both | a small team has one person for everything |
| The server records who approved and does not compare them with the author of the source | the core never reads sources, so it cannot know their author |
| The proposal may name the expected approver, and the change page shows whether the approval came from that person | a mismatch is visible, and nothing is refused |
| A person may approve Scenarios they wrote by hand | an approval is a statement of intent, not an independent review |

**The cost.** An approver who cannot read code must understand a Scenario from its text alone. That puts pressure on how Scenarios are written.

Example: in `payouts` one person holds every right today. Suppose a finance lead writes `approval-rules.md` for the first release. They get a login with only the right to approve. They read the Requirements written from their file on the change page and approve them. The first person accepts the change.

Later: a right limited to some capabilities.

Open: the name of the review kind for the early look.

### The change page

**The page is a comparison of two trees in terms of the model:** the change branch against `main`. Nobody creates it. It appears on the first sync from the branch, at the latest on the first CI run of the pull request. It always shows the latest synced content.

**It shows what a person needs for one change:** the diff of intent (Scenarios and terms added, changed or removed), the status of every touched Requirement, open issues from reviews, code outside every root, and weak evidence notes.

| On the page | Belongs to |
| --- | --- |
| Name, goal, increments, sources | the change |
| The initiative whose map lists it, and that row | the initiative |
| Work records that carry its name | the change |
| The review of the whole change | the change |
| Status of each touched Requirement on this tree | the Requirement |
| Reviews and their issues | the Requirement, capability or term they judged |
| Approval of Scenarios, acceptance | the content of each part |

**A change has no status of its own.** "Ready to merge" is computed from the rows.

**The release page is the change page with another pair of trees:** what runs now against the candidate. A Requirement has its own page, which shows it on any tree.

### Pages by audience

**Server pages by audience:** Requirement, mechanism, Check, change, release and deployment pages; promises for intent owners, mechanisms for engineers; deferral rights follow the kind of Check. Example: an analyst opens the page of the Requirement `payout-is-approved-only-by-finance`, and an engineer opens the page of the mechanism `limit-cache`.

**A deployment has no status of its own.** It shows the counts of the statuses of its Requirements, those of its mechanisms included, and its findings, like a change. Example: the page of a deployment of the payouts product counts its proven and incomplete Requirements and lists its findings.

### The merge gate

**The gate is a commit status that the server sets on the head of the pull request.** It is set when three facts are true. The order does not matter, and the status turns green when the last fact arrives.

| Fact | Who supplies it |
| --- | --- |
| This commit has this content, and here are the Check results | CI |
| For this content nothing is owed and reviews are current | computed by the server |
| This content is accepted | a person on the page, or a grant |

**Acceptance is stored per part and covers the full content of the change.** It follows content, not commits. A rebase that touches none of the parts keeps it. A later commit that changes one part makes only that part "changed since acceptance".

**The gate counts reference results.**

| Situation | What the merge gate counts |
| --- | --- |
| The Check can run in a reference environment | only its reference result |
| The Check cannot run there | its local result, shown as "local result only" |

**Three rules for a local result.**

- A person must accept that part. The change page names the Check and the machine it ran on.
- A grant never accepts it. A local result can be written by the session that wants the merge.
- "Cannot run there" is computed: no listed reference environment has the facilities the Check's suite declares. Nobody types it.

**Why local results do not count in general.** CI runs every Check it can anyway, so a local result adds nothing where a reference result is possible. It stays the author's fast loop.

**The cost.** A team with many Checks that need special hardware gets many "local result only" parts, and each one needs a person.

Example: the CI of `payouts` runs on `ubuntu-24.04`. Suppose a Check of `payouts-cli` needs the macOS keychain. It can never have a reference result. It runs on a developer's Mac, the change page shows "local result only" for it, and the merge waits for a person's acceptance even if a grant covers the rest.

**The server holds a token for the git host that can write commit statuses and nothing else.** Where the server cannot reach the git host, a CI job asks the server and waits. This is an adapter per git host.

Example: the branch `instant-payouts` gets its page on the first sync. A person accepts while CI is still running. If an agent then pushes a fix to one file, the status goes back to pending and the page shows that one file as changed since acceptance.

### The deployment gate

**The server gives the decision and never performs the act.**

| Function | Where it belongs |
| --- | --- |
| What a deployment to an environment requires | declared as data in the model repository. It is a rigor declaration, and intent lives with the model |
| The verdict, with reasons | computed by the server |
| A person's acceptance | a page on the server, or a grant per environment |
| The signed statement, bound to the release content and the environment | issued by the server |
| Refusing a deployment | the team's own tools, through an adapter |
| Rolling out and rolling back | the team's deployment tool |

**Why the server does not deploy.** The judge should not be the actor: a server with cluster credentials makes a break-in to the server a break-in to production. And every team already has a deployment tool.

**There are three places for an adapter.**

| Place | Strength | When |
| --- | --- | --- |
| A required status on the release pull request | weakest. It reuses the git host adapter of the merge gate | first |
| A hook before the deployment tool syncs | stops a sync of something that was merged anyway | Later |
| A rule in the cluster that admits only images with a valid signed statement | strongest. It holds even when someone goes around the pipeline | Later |

**The cost.** With only the first adapter, a person with cluster access can still deploy anything. The verdict then informs and does not prevent.

Example: in `payouts` a release is a pull request in `payouts-deploy`, the repository that owns the environment, and it names images by digest. The server sets a status on that pull request when nothing is owed for the release content, the image scans are clean and a person accepted the deployment on a page. The person merges and the deployment tool applies it. The server never holds a credential for the cluster.

**What the gate waits for.**

| Rule | Why |
| --- | --- |
| The verdict is computed on a project tree: the candidate for what the release changes, and what runs now for everything else | a team that deploys one service does not rebuild the world |
| A Requirement is waited for when any input of its Checks, or any of its roots, differs between what runs now and the candidate | the set is computed, and it shrinks by itself when the grain of inputs gets finer |
| Checks in other repositories that became owed are in that set | a merge does not wait for them, so this is the only place that does |
| A person may accept a deployment while something is owed, and the record names what was owed | one slow pipeline elsewhere must not hold production forever, and the acceptance is an informed one |

**The cost.** A deployment of one service waits for the CI of every repository whose Checks start that service. With component grain that is nearly every consumer.

Example: a release changes only the component `api` of `payouts`. The gate waits for the Requirements with a root in the areas `api` or `export-templates`. If Checks in the repository `payouts-cli` start `api`, it waits for their Requirements too. A Requirement that lives only in the area `website` is not waited for. If such Checks in `payouts-cli` have not run against the new API content, the verdict names them, and the person either waits or accepts with that written down.

### Exploratory testing

**Exploratory testing is one small server feature, built after the server's evidence features:** a session record on a deployment with optional links to Requirements or Scenarios and its findings, never worded as passed. Adapters import runs from testing tools, keep their origin, and map a tool's pass to "looked at, found nothing". No scripted manual regression, test cases, steps or plans. Example: a person tries to approve payouts on a deployment for an hour, and the record links `payout-is-approved-only-by-finance` and holds one finding.

Alpha.14 builds no server code for the pages by audience, the deployment's counts or exploratory testing.

### Grants

**A grant supplies the "accepted" fact for the content it covers.** The server records the acceptance as "by grant" and names the grant and the person who gave it. The other two facts of the gate stay.

**A grant accepts only the parts it covers.** In a mixed change the rest waits for a person. The page shows which is which.

**A grant does not accept a file whose authorship chain has a gap.** That part waits for a person, the same way as a part above the ceiling, and the page says which version has no record. There are two reasons. A grant is suspended after a failure attributed to work done under it, and with no author nothing can be attributed. And the trial behind the grant measured recorded work, so an unrecorded edit is work the trial never saw. Independence is not the reason: a reference reviewer is a fresh session started by the runner job, whoever the author was.

Example: a fixing agent on a runner repairs `ApiKeyOperations.cs` after a failed Check. Before the merge, somebody pushes a hand edit to the same branch. The grant accepts the rest of the change and leaves this file for a person, marked "author unknown".

**A grant never removes** the approval of Scenarios, a review where the Requirement requires a person, or the overruling or deferring of an issue.

**A person revokes a grant at any time. The server suspends it after one failure attributed to work done under it.**

**A suspended grant is a grant back in trial.** There is no separate suspended state. The failure is shown on the page of the grant.

| Rule | Why |
| --- | --- |
| Suspension puts the grant back in trial | trial already means "everything except accept" |
| Only a person activates it again, on the grant page, with a reason | it is the same decision that activated it the first time |
| A pull request accepted by the grant and not yet merged loses that acceptance | the gate counts a grant's acceptance only while the grant is active |
| Changes already merged under the grant stay merged, and the page lists them | a person may want to look at them again |
| A grant's terms never change. Another scope, ceiling or runner class is a new grant, which starts in trial | evidence always belongs to exactly the terms it was gathered under |

**The cost.** Attribution follows the authorship chain per file, so it is coarse. A grant may be suspended for a failure it did not cause, only because its work touched the file. That errs on the safe side and costs a person's attention.

Example: a grant covers `Partners/` in `payouts` with ceiling A. A fix to `ApiKeyOperations.cs` merges under it. After the next deployment a Check on the running system fails, and the chain of that file leads to the fixing agent's record. The grant goes back to trial. A second pull request that it had accepted now waits for a person. The person reads the failure and either activates the grant again with a reason or leaves it in trial.

**The class of a change is computed from what differs between the two trees.** Nobody names it, and an agent cannot label its own change.

| Class | What differs | Why the risk grows |
| --- | --- | --- |
| A | product code only | the tests a person already trusted still judge it |
| B | also roots or choices | the place of the realization moved |
| C | also tests or Check declarations | the change touched its own judge |
| D | also Requirements, Scenarios, terms or rigor declarations | the intent changed |

**A grant names a ceiling: A, B or C.** A change above the ceiling waits for a person. Class D is never under a grant, because a grant never removes the approval of Scenarios.

**The class of a file comes from where it is, and a doubt counts as the judge.**

| Changed file | Class | How the core knows |
| --- | --- | --- |
| `intent.md`, a rigor declaration, the project file, an installed skill file | D | the path |
| `azimuth/execution-context.toml` | D | the path |
| `verification.md`, a file with a marker, any file inside a suite's folder | C | the path, the marker, the suite's declared folder |
| `realization.md` | B | the path |
| A structure profile, and the files of its planted cases | C | the `profile` of an area, and the `planted` of its rules |
| A concern file of a structure profile | C | the `include` of the structure profile |
| `azimuth/views.toml`, a file in `azimuth/views/` | A | the path |
| Everything else | A | it is what remains |

Every file inside a suite's folder is part of the judge, with or without a marker. The reference graph only adds to this: it finds apparatus that lives outside the suite's folder and raises those files to class C. It never lowers a file.

The project file is class D. It says which suites exist and which command judges them. The areas in each `repository.toml` are class D too, because they say which files an area holds.

**A pattern's files take the class of a capability's file with the same name.** Its `intent.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. An edit of a pattern raises the class of a change as the same edit in a capability would, although it reaches every use. `azimuth change diff` shows how far it reaches.

The suite's folder is a hand-written list. It is allowed here because it can only raise a class. A hand-written list is forbidden only where it narrows.

The cost. A harmless file in a test folder, such as a note or a data file, makes a change class C.

Example: the API test project of `payouts` holds a folder `Harnesses/` whose files have no test method and so no marker. One of them is the code every component test calls the API through. An agent fixes a bug in a feature and, to make a test pass, changes that harness so that it retries a failed request. No marked test changed. The change is class C, and `azimuth change diff` lists the harness file under "the judge changed".

**A change to a rigor declaration is class D.** The gate computes from the change's own tree, because new Requirements exist only there. So a change could delete a declared review and need less proof for itself. Counting it as a change of intent means that no grant ever covers it and a person sees it on the change page.

**Removing proof is class D.** A change that removes a Check, or removes a marked test of a Check, is class D. Adding a test or a Check, and editing a test, stay class C. Every result stores the names of the tests it enrolled, so "fewer than before" is a comparison of two lists.

What this does not catch: a test that is kept and emptied, so it asserts nothing. That stays class C. Its guards are Challenges and, where one is declared, the review.

The cost. A renamed test looks like one test removed and one added, so on the server rung a pure rename is class D and waits for a person. So does merging two tests into one. The alternative is to trust an agent's word that a removal was only a rename.

Example: a grant with ceiling C covers the area `api`. An agent's change makes a Check fail. It deletes the test and the Check's line in `verification.md`, and everything else passes. The change is class D, the grant does not apply, and the change page shows "1 Check removed".

**The class has two levels of sight.**

|  | The preview in the CLI | The class the server computes |
| --- | --- | --- |
| Reads | declarations and marker lines in source, on both trees | the test names stored with the results of both trees |
| A removed Check | seen | seen |
| A removed marker line | seen, as "1 marker removed" | seen |
| A test deleted under a marker on a class | not seen | seen |
| A renamed test | not seen | seen, as one removed and one added |

The preview builds nothing, so it knows marker lines and never test names. Counting the tests under a class needs knowledge of the language, which the core does not have.

**The preview says what it cannot see.** For every changed file that holds a marker, `azimuth change diff` adds the line "tests in this file were not compared". The scan cannot tell a marker on a class from a marker on a method, so it says this for both.

**A file that the target does not have is not named there.** The line exists because the preview cannot see a test that was removed inside a file, and a new file cannot have lost one. It is absent from the plain form and from `not_compared` of the structured form. A new file with markers shows through its effect, the Checks that got a marked test.

**The command is `change diff` because it compares, and it takes no id.** The word `show` belongs to the commands that take an id and print one thing. In the plain form each id stands on a line of its own under its kind, because a person reads this list at the stop before a merge. The earlier name `change show` is not kept as a second name.

The cost. On the core rung an agent can delete one test from a marked class, and the preview reports class C. The person's reading of the diff at merge is the only guard there.

Example: a test class in `payouts` has 14 tests and its markers sit on the class. An agent removes one of the 14 to get a green run. No marker line changes. On the core rung `azimuth change diff` prints class C and names that file as not compared. On the server rung the result at the head lists 13 test names where the target's result lists 14, and the change is class D.

**The class is status.** It exists only when there is content to compare, and it is computed again after every push. The CLI can compute it from the working tree as a preview. The gate uses only the class the server computes for the head.

**The target branch is named in the project file, and the preview compares with the common ancestor.**

| Question | Answer |
| --- | --- |
| Where is the name? | one line per repository in the project file. `azimuth init` writes it from what git already holds locally |
| Which commit? | the common ancestor of the current commit and the target branch, never the tip of the target |
| Which copy of the branch? | the remote-tracking one as last fetched, or the local one when no remote exists. The CLI never fetches |
| On the target branch itself? | the change is the working tree against the last commit |
| Another base? | `azimuth change diff --target <ref>`, for a change that builds on an unmerged one |

The tip of the target holds work that landed after the branch started. Compared with the tip, that work looks like something this change removed. If it added a Check, the preview would say "1 Check removed" and class D for a change that touched nothing of the kind.

A stale target errs upward. If the local copy is old and the branch has merged newer work, the preview shows a wider change and possibly a higher class, and never a lower one. A missing ancestor is a named state: in a shallow clone the CLI says "the common commit is not in this clone" and guesses nothing. Changing the line is class D, as everything in the project file.

The cost. The preview does not show what the change will meet on the target at merge. That stays with the CI job on the merged result, and with the server.

Example: a branch is 22 commits ahead of `main` and 3 behind. Compared with the tip of `main`, those 3 commits would appear as edits this branch undid. Compared with the common ancestor, the change is exactly the 22.

**A grant does not decide what an agent may do.** It decides only whether the finished result merges without a person. A change that ends above the ceiling is not lost. It waits as a finished change for a person to accept or reject.

**One risk.** The author can see the class and the ceiling, so an agent may skip a test it should write in order to stay in class A. The guards are the reference review and the suspension of the grant after one attributed failure.

Example: an edit to `Partners/ApiKeyOperations.cs` alone is class A. Add an edit to `tests/Api.Tests/Partners/ApiKeyStateTests.cs` and the change becomes class C. A grant with ceiling A accepts the first change and leaves the second for a person. A fix that needs a new test is class C at once, so a ceiling of A gives autonomy only for fixes that existing tests already catch.

**A grant starts as a trial.** In trial it does everything except accept.

|  | Trial | Active |
| --- | --- | --- |
| Reference reviews are owed for the content it covers | yes | yes |
| The server computes "this grant would accept" | yes | yes |
| Who supplies the "accepted" fact | a person, as before | the grant |

**The evidence for a grant is a comparison per change.**

| The trial said | The person did | Meaning |
| --- | --- | --- |
| would accept | accepted unchanged | agreement |
| would accept | asked for a fix or rejected | the dangerous case: the grant would have merged it |
| would not accept | anything | the grant was careful |

**The grant page shows these counts and the cases behind them.** It also shows later failures attributed to content from the trial period. Azimuth sets no threshold. A person reads the cases and activates the grant.

**Two limits.** A trial costs tokens, because reviews run that no gate needs. A person who accepts without reading produces false agreement, so later failures are the stronger signal.

Example: a trial grant covers `Partners/` in `payouts` with ceiling A and the CI runner class. The developer accepts changes as usual for a month. The page then shows the changes of class A, how many were agreements, and each case where the reference review was clean and the developer still asked for a fix.

### Runners

**A runner is a machine role that does work without the author's hands on it.** A CI job and a pool worker are runners. Runners sit on the autonomy rung of the adoption ladder. A team below that rung never registers one.

**Agent, role and runner are three separate things.**

| Word | What it is | Answers |
| --- | --- | --- |
| Agent | a model session with a configuration: model, effort, guidance, harness | who did the work |
| Role | what that session does in one task: author or reviewer | what it did |
| Runner | the machine role and credential the work ran under | where it ran, and whether the author could reach it |

**They combine freely.** Author and reviewer are roles, not kinds of agent. The same configuration can author in one task and review in another. A runner can start an authoring agent, a reviewing agent, or no agent at all: a CI job that only runs Checks is a runner with no agent in it. An agent can also work with no runner, under a person's login.

Example: in `payouts` today a Codex worker writes code and a second Codex session reviews it, both under the developer's login. The job in `.github/workflows/checks.yaml` is a runner with no agent. In an autonomous loop the first two move under runner classes: a pool worker that fixes a failed Check is an author on a runner, and a second runner session reviews its work.

**The rules that decide whether a review counts look only at the author and the reviewer.** Independence compares the reviewing session with the authoring session. The weak-evidence mark compares their configurations. The reference rule looks at the credential the review arrived under. None of them looks at any other record.

**Coordinating is recorded work, for cost only.** A coordinating work record carries the agent, the time, the usage and a free label, and names no content it produced. It can never make a review count or fail. It is optional: a harness with no coordinator writes none.

**A coordinator that edits code is the author of that edit.** The edit gets an author's work record, and a review of it by the same session is refused, like any review by its own author.

**One limit.** A coordinator writes the reviewer's brief, so it can influence a review without authoring anything, and the rules do not see that. For a local review the accepting person is the backstop. For a reference review the runner takes its handoff from the server and its guidance from the target branch, so no coordinator stands in between.

Example: in `payouts` a coordinating session on one vendor's model starts authoring and reviewing workers on another vendor's model. Without a coordinating record the work log shows the workers' cost for each increment and hides the coordinator's share.

**A runner credential is issued to a runner class, not to a person.** It lives only where the runner works, such as the CI secret store or the environment of a pool worker. The session that wrote the code never holds it. A record that arrives under it was produced where the authoring session had no hands.

**A person registers a runner class on the server and states its properties.**

- Fresh checkout of a named commit, with nothing left from another session.
- Which secrets it can reach.
- Network: open, allow-list or none.
- What it can write outside the checkout, for example pushing to a branch.
- Which facilities it has, such as Docker.
- The paths that define it.
- How its credential is kept away from authoring sessions.

**Every record submitted under the credential carries its class.**

**Azimuth neither prescribes nor verifies the sandbox.** Anything a runner says about its own isolation is self-reported, so the properties are a person's statement made at registration. A laptop worktree, an OS sandbox, a container, a CI machine and a pool worker are different classes with different declared properties.

**The credential proves where work ran, not that the work was good.**

Example: the job of `payouts` in `.github/workflows/checks.yaml` runs on a fresh `ubuntu-24.04` machine and reads its token from the CI secret store. A session on a developer's laptop cannot submit under that identity. A worker started in a worktree on the same laptop has neither fresh files nor a credential of its own.

**A runner takes work only from the server.** The server computes what is owed: Checks, reviews and failures. A runner asks for it.

**Taking a task is a work record.** The runner writes "began" for a task and for the content the task applies to. The task is taken while that record has no matching end and is younger than a time limit. "Taken" is status computed from records, so there is no queue.

**The issue tracker is not a source of work.** An issue is where people see a failure, with a link back to the server. Most work for a runner is not a failure and has no issue.

Example: an edit of the approval policy makes the review of `payout-is-approved-only-by-finance` stale. Nothing failed, so no issue is filed. A reviewing runner finds the review by asking the server, and a second runner sees it as taken.

**A runner may take several tasks at once.** There are two kinds of batch.

| Kind | What is shared | Consequence |
| --- | --- | --- |
| Several tasks in one job | the checkout and the setup. Each task gets its own fresh session | none for trust |
| Several tasks in one session | the agent's context | attention may thin out, and usage cannot be split per task |

**Four rules keep a batch honest.**

- Each task is taken on its own, with one "began" record per task.
- Each review stays its own record with its own subject, even when one session wrote several.
- One work record names every task of the session. Its usage belongs to the batch, and Azimuth does not invent a split per task.
- A batch never mixes roles. A session that authored content never reviews it.

**Azimuth sets no size limit.** The batch size is on the work record, so the work log can show whether batched reviews miss more than single ones. A fixed limit would be a guess.

Example: an edit to `Partners/ApiKeyOperations.cs` makes stale the review of every Requirement rooted in that file. One runner job takes them all. A harness may start one session per review, or one session that reads the file once and writes one review record per Requirement.

**Taking a task prevents duplicate work, not wrong work.** Correctness comes from digests. A record is submitted against the content it applies to, and it is refused only when that content has moved.

| Situation | What happens |
| --- | --- |
| The session dies | the task frees itself when the limit passes. Nobody cleans up |
| The session is slow and submits after the limit | the record is accepted, if the content has not moved |
| A second runner took the task meanwhile and both submit | two reviews of one content. Both are valid records, and some work was wasted |
| Two authors both fix one failure | the first accepted change wins. For the second, the failure is no longer owed |

**There is one time limit per role, set by the project.** A review and a fix differ a lot in length. There is no extension and no heartbeat.

Example: a runner takes the review of `api-keys-are-never-disclosed` and its machine is cancelled halfway. Nothing is written. After the limit, the next run takes the same review. Had the first runner only been slow, its late review would still count, because `ApiKeyOperations.cs` did not change in between.

Unmeasured: the default length of each time limit.

**A runner is never defined by the change it judges.** A runner takes its job definition and its guidance from the target branch as already merged. It never takes them from the tree of the change it works on.

A runner class lists the paths that define it, each as an area with a path inside it. A change that touches those paths is never covered by a grant. A person accepts it before it becomes the new definition.

**The cost is accepted.** A change that improves the review guidance is reviewed under the guidance in force before it.

Example: `payouts` keeps the reviewer's guidance in `.agents/skills/azimuth-review` and the runner's job in `.github/workflows/`. A change that edits `ApiKeyOperations.cs` and also softens that skill is still reviewed under the skill as it stands on `main`, and it needs a person's acceptance because it touches a defining path.

**A runner may run anywhere, including a developer's laptop.** A runner is a role with a credential and a registered class. It is not a place. What matters is one separation: the session that writes the code cannot read the runner's credential.

| Setup on a laptop | Can the authoring session read the credential | Result |
| --- | --- | --- |
| Same user, token in a file or an environment variable | yes | not a runner |
| A separate OS user, a VM or a container that holds the token, which the authoring session cannot enter | no | a runner, registered as its own class |
| The authoring session runs in a sandbox that blocks the token's location | no, while the sandbox holds | a runner, with a weaker declared property |

**The owner of the machine can always read the token.** That is accepted. The threat is an authoring agent that writes its own review, not the person.

**A reference review is a review submitted under a runner credential.** Any other review is a local review. This is the same split as for Check results: CI is one runner class, and a reference result is a Check result submitted under its credential.

|  | Local | Reference |
| --- | --- | --- |
| Check result | any machine, can fool only that machine | submitted under CI's runner credential |
| Review | any session, with a self-reported actor | submitted under a runner credential |

**With a person accepting, a local review counts.** The person is the backstop.

**Under a grant, only reference reviews count.** A grant names the runner classes it accepts. A team may accept only CI classes, and a solo developer may accept a laptop class. Azimuth records the choice and does not judge it.

Example: a Codex reviewer started by the coordinator under the developer's own user produces local reviews. They are enough while the developer accepts each change on the page. The same reviewer running as a second OS user that owns the token produces reference reviews on the same laptop.

**The local review stays as an optional fast loop.** A review through a runner takes minutes per round, so issues are cheaper to find and fix on the developer's machine first. This is the same habit as running tests before pushing.

**A runner owes a reference review only for content covered by a grant, in trial or active.** Where no grant covers a change, nothing is owed to the runner. The change waits for a person, and a local review is enough for that person's acceptance.

**A runner never reviews content that already has a current reference review.** Reviews are keyed by the digest of the content they judged, so only Requirements whose content changed are owed.

**Under a grant the same content may be reviewed twice.** Once locally and once as a reference. The reference review reuses nothing from the local one, because that would defeat its independence. In a loop with no developer machine there is only one review.

Example: an agent on a laptop edits `Partners/ApiKeyOperations.cs`. A local reviewer finds an issue, the author fixes it, and a second local review is clean. After the push, a runner asks the server what is owed. With no grant covering the change, the answer is nothing, and the developer accepts on the page. With a grant, a reference review of `api-keys-are-never-disclosed` is owed, the runner does it, and a clean result turns the gate green with no person involved.

**What Azimuth ships for runners is a loop of three steps.** It does not ship a harness.

| Azimuth ships | Azimuth does not ship |
| --- | --- |
| Ask: "what is owed and ready for my class?" | a scheduler |
| Begin: the "began" record plus the complete handoff | an agent pool |
| Start: a harness adapter that starts one session from the handoff, one adapter per harness | a sandbox |
| A job template that runs these three steps, as the reference runner | model access |

**The agent submits its own record through the CLI.** That closes the work record.

**A runner job may sync on behalf of its session.** The job calls `next` and `begin` before it starts the session, and it runs `azimuth sync` after the session ends. The agent inside needs no network and never sees the runner credential. So a runner class with no network can still review, and the credential is kept away from the reviewing agent as well as from the author.

**Something the team already has wakes the loop.**

| Wake-up | Works for | Needs |
| --- | --- | --- |
| A CI trigger on a pull request | reviews of a change | nothing new |
| A timer that asks the server | everything, with a delay | nothing new |

Later: the server calls a webhook when work appears, through one more adapter.

Example: a scheduled Check fails on `main` in `payouts` at night. No pull request exists, so no CI trigger fires. A job in `.github/workflows/` asks the server on a timer, finds the failure owed to an author, and starts a fixing agent.

**Three commands in the group `work` are the whole interface between the core and any process.**

| Command | What it does | Writes a record |
| --- | --- | --- |
| `azimuth work next` | lists owed and ready work. This is Ask | no |
| `azimuth work begin` | takes one or more tasks, or opens work the core cannot compute, such as implementing an increment. Returns the handoff | "began" |
| `azimuth work update` | records the result of a handoff: a review, an answer to an issue, or the end of the work. Closes the work record | yes |

**Listing never takes.** `next` only lists, and `begin` is the single way to start any work, on a developer's machine and on a runner.

**Checks are not taken.** Their results arrive through `azimuth run`, and a duplicate run is harmless.

**All three commands work with no network.** Each one only reads or writes the local store.

| Command | With no network | Missing until the next sync |
| --- | --- | --- |
| `azimuth work next` | computes owed work from the working tree and the records this machine holds, and says when the last sync was | what others submitted since then, and tasks others took |
| `azimuth work begin` | writes the "began" record to the outbox and returns the handoff | nobody else sees the task as taken |
| `azimuth work update` | writes the result to the outbox | the server has not received it. It is accepted later if the content has not moved |

**The worst case with no network is duplicate work.** What never works without the server is what only the server can state: the merge gate, a person's acceptance on a page, a grant, and reference results.

**The core has no workflow.** Three things are easy to confuse.

| Thing | What it is | Where it lives |
| --- | --- | --- |
| Owed work | what a gate still waits for, computed from the rigor declarations | the core |
| Work records | a `begin` and an `update` around any piece of work | the core and the server |
| The route | the order of steps a team follows: explore, write intent, plan, implement increments | the process layer, as prose skills and the plan |

**An increment belongs to the route.** The plan names it and a person approved the plan. The core records the work on it and sees the increment only as a label on work records. It never produces an increment as a task.

**A review is keyed by content, not by an increment and not by "finished".** It is owed whenever the content of its subject has no current review. Review records therefore appear at whatever moment the reviews run.

|  | Decides |
| --- | --- |
| The gate | a current review must exist at merge |
| The route | when to run the owed reviews before that: after each increment, or once at the end |

**A review after an increment is meaningful** because the model says only what is built at the end of each increment. Each touched Requirement is then a true account of the code.

**An in-process review is a different thing from a declared review.**

|  | Declared review | In-process review |
| --- | --- | --- |
| Who asks for it | a rigor declaration, through `azimuth work next` | the route |
| Subject | the content of a Requirement or a capability | anything, for example one task's diff |
| Leaves | a review record and a work record | a work record only |
| The gate | waits for it | ignores it |

**An in-process review counts only when it is declared as a review kind.** Then it becomes owed work with records.

Example: the second increment of a change adds a Scenario to `payout-is-approved-only-by-finance` and the code for it. At its end, `azimuth work next` lists the review of that Requirement, because its content changed. It does not list `payout-is-sent-at-once`, which was reviewed in the first increment and did not change.

**The review loop.** A review is the whole loop: it opens when what it watches changes, it is made of rounds, and it closes when a round leaves no open findings. An increment is done when lint is clean and the Checks pass. A reviewer records a round. With no issues the loop ends. Otherwise the author fixes or answers each issue, lint and the owed Checks run again, and the reviewer records the next round.

In the rules of a round, an open finding is an issue with no outcome. A remark never holds a review open.

**A finding is tied to the files it is about.** A later round reads the files that changed since the round before and the files of open findings. A bug that an earlier round missed in a file that did not change does not hold the review open. The reviewer records it as a late finding outside the loop, and it becomes a map row or a question for the person. Many late findings show that the first round was weak.

Example: the first round on `payout-is-approved-only-by-finance` raises one issue in `ApprovePayout.cs`. The author fixes it. The second round reads that file, finds the issue fixed and raises nothing new, so the review closes.

| Rule | Why |
| --- | --- |
| An issue belongs to the Requirement, not to a digest | otherwise a one-byte change makes the old review stale and the issue vanishes with it |
| One answer, then a person. The reviewer withdraws the issue or keeps it. If it is kept, a person decides | agents do not argue in circles |
| A round limit, three by default. Then the loop stops and a person is called | usually the plan was wrong, and more fixing will not repair it |

**The count of a reviewer's rounds starts again after `azimuth review reopen` and after a round of that reviewer that leaves no open finding.** That round closes the loop, and the next change opens a new one. Example: the second round of `reviewer-1` leaves nothing open, a later edit makes the review stale, and the next round of `reviewer-1` is the first of a new count.

**When an owed review is closed.**

| Rule | Why |
| --- | --- |
| Whether an owed review is closed is computed from records every time and never stored | a stored "accepted" flag is one more thing somebody can write |
| It is closed when a current review exists and no issue on that Requirement and review kind is open, whoever raised it | a second review cannot erase what the first one found |
| Only a session that passes the independence rule may mark an issue fixed or withdraw it | otherwise the author closes the objection to its own work |
| When another session withdraws an issue than the one that raised it, the page says so | fresh sessions are normal on runners, so it is allowed and visible |

**The second rule prevents reviewer shopping:** an author that starts reviewers until one of them finds nothing.

**The cost.** A wrong issue from a weak reviewer blocks until someone deals with it. The way out is the loop above: the author answers once, and then a reviewer withdraws the issue or a person overrules it.

Example, with a supposed issue: a reviewer of `api-keys-are-never-disclosed` in `payouts` raises one issue, that `RotateAsync` writes the presented API key to a log. The author starts a second reviewer, which finds nothing. The obligation stays open, because issue 1 of the first record has no outcome. After the fix in `ApiKeyOperations.cs`, a reviewer marks it fixed on the new content, and the obligation closes.

**A reviewer raises two kinds of things: an issue and a remark.** An issue says that the code breaks a Scenario or a choice, with the input that shows it, or that the code does something nothing asks for. Anything else is a remark: structure, naming, a doubt, a possible improvement. The reviewer sorts them when raising them, by naming what each is measured against. An issue blocks until it has an outcome. A remark blocks nothing, needs no act of anybody and never keeps an owed review open. A remark is a part of the review record like an issue, numbered with the issues and marked as a remark.

**A behavior defect that no Scenario covers becomes a Scenario.** The Scenario is added, which is a change of intent that a person sees, and its Check does not pass yet. Azimuth already shows that as owed, and it closes by itself when the Check passes. So the list of remarks holds only what has no Scenario form.

**An issue can be deferred: true, and not now.** That is a fourth outcome, beside fixed, withdrawn and overruled, and its record is a deferral record. An overrule says that the reviewer was wrong. A deferral says that the reviewer was right and that the Requirement is merged with a known break. So only a person decides it, and the change page shows it before the merge.

**Every issue and every remark has an anchor, and the anchor decides when it comes back.**

| It is about | Anchor | It is shown again when a change |
| --- | --- | --- |
| one behavior | a Scenario | edits that Scenario, its Checks or their tests |
| how a Requirement is built | a Requirement | touches its text, its tests, or the code under its roots |
| structure across Requirements | a capability | touches anything in the capability |
| a word that is used loosely | a term | edits the term or a Scenario that uses it |
| code that nothing asks for | the file or the area | touches that file |

It takes the narrowest anchor it is about, and a reviewer cannot raise one without an anchor. At the first stop of a change, before any code exists, the CLI shows the deferred issues and the open remarks of the anchors that the change touches. They are paid in this change or confirmed again, and the review of the change gives each of them an outcome. A change that removes an anchor has to deal with what is anchored there, and lint reports it. Everywhere else remarks are shown as a count, and `azimuth requirement show` lists the deferred issues of its Requirement.

**Until anchors are built, a remark is tied to the files it names.** Example: a remark that a name in `ApprovePayout.cs` misleads is tied to `ApprovePayout.cs`.

**No agent sorts through the list by the calendar.** While the content of an anchor has the same digest, what is anchored there is as true as on the day it was raised, and where the content changed, the work brings it back. Later: a filter that merges duplicates when a review is recorded. Later: an agent that groups the remarks of one capability and turns a recurring remark into one proposal, a missing Scenario, a decision or an enforcer. Such an agent may order, group and propose, and it never gives an outcome.

The cost. A real defect can sit among the remarks, when the reviewer could not name the Scenario that it breaks. The anchor only makes sure that it is read again at the right place. A remark on code that nobody touches stays forever. And a person now has one more thing to decide, though only for an issue that was kept after the author's answer.

Unmeasured: whether a limit of remarks for one Requirement, or their age in the status, is needed against a list that only grows.

Example: a reviewer of `overview-lists-the-payouts` raises one issue and two remarks. The issue: the page shows an instant payout that the flag for instant payouts hides, with the request that shows it. The remarks: a helper duplicates one of the approvals page, and a name misleads. The author fixes the issue. The remarks stay on the Requirement. Three weeks later a change edits that Requirement's Scenario, and its first stop lists both remarks.

**An issue is a part of the review record that raised it.** A review record with several issues is one statement by one reviewer about one content, so it is one record, and its issues are numbered. An issue is named by the digest of that record plus its number.

**An issue has no stored state.** Its later history is separate records that point at it, and "open" means that no record gives it an outcome.

| What happens | Record | Written by |
| --- | --- | --- |
| The author answers | an answer record | the author |
| It is fixed | the next review record says so | a reviewer, on the new content |
| It is withdrawn | a withdrawal record | the reviewer who raised it |
| It is overruled | an overrule record | a person |

**A round marks an issue fixed with the input entry `{"kind": "fixed", "issue": "9f3a#1"}`.** The record stores the name of the issue under `fixed`. A reviewer may fix only issues that they raised, and `azimuth review record` refuses a round that fixes another reviewer's issue. Example: `reviewer-1` raised `9f3a#1`, so a round of `reviewer-2` that lists it as fixed is refused.

**An overrule and a deferral are recorded only from the server rung,** because each is a decision of a person. On the core rung a kept issue stays open in the status, and the person's merge stands for the ruling.

**Issues are never files in the tree and never entries in the team's issue tracker.** They follow the path of every record: the outbox, the store, then the server. On the core rung they do not leave the clone, so another machine and CI never see them.

Example: a reviewer of `api-keys-are-never-disclosed` finds that a rotation writes the presented API key to a log line in `ApiKeyOperations.cs`. Its review record holds that as issue 1. The author removes the key from the log line. The next review record says "issue 1 of that review: fixed" and raises nothing new.

**One review kind is built in, the review of a Requirement, and a project may declare more.**

|  | The review |
| --- | --- |
| Question | for the code part, the four questions under What the reviewer judges. For the Checks part, whether the Checks, their controls and their Challenges are adequate |
| Declared by | `Review: required` in `verification.md` |
| Stale when | something it watches changes, see When a review is current |
| Also waits for | for the Checks part, a valid Challenge result and a disposition for every Challenge finding |
| The change class that touches its subject | A, B and C |

**A further kind is declared as data.** The declaration gives its subject, its questions, who may review, the gate that waits for it and its guidance. A review of a whole capability is an example. Declared kinds share everything with the built-in one: the loop, issues and their outcomes, local and reference reviews, and validity by content.

**The default process ships the kind `view-grounding`.** It judges one slot of a view, see Views. No gate waits for it by default, and a project may make the merge gate wait for it in its own declaration of the kind. Example: a team that shows `context` to its partners makes the merge gate wait for `view-grounding` on the slots of `context`.

Example: for `payout-is-approved-only-by-finance` an edit of the approval policy makes the review stale, and so does an edit of the test file of its Check. An edit of the money type keeps it current.

**Every review kind uses one record type.**

| Field | The review | A declared kind |
| --- | --- | --- |
| Review kind | the built-in one | its declared name |
| Subject | a Requirement, by id | whatever it declares, for example a capability |
| Parts, each with a digest | what it watches, see When a review is current | the parts its declaration names |
| Answers | to the kind's questions | to the kind's questions |
| Issues | numbered | numbered |

**What differs between kinds is data, never structure.** The kind decides which parts are named and which questions are asked. A project that declares a new kind needs no new record schema and no code in the core.

**Issues can be raised in a review of any kind,** and they are answered, fixed, withdrawn, overruled or deferred in the same way.

**A Challenge finding is not an issue, and it gets one of three outcomes in the same way.** A finding comes from a run, not from a reviewer. It is named by the digest of the Challenge result record plus its number.

| Outcome | What it means | Who or what gives it | Where it is kept |
| --- | --- | --- | --- |
| Gone | a new Challenge run on the changed content no longer reports it | computed from the new result | nowhere, it is status |
| Not a violation | the change the tool made breaks no Scenario | the reviewer, with a reason | in the review record |
| Accepted | the gap is real and the team lives with it | a person, from the server rung | a record by that person |

**A disposition is one of the last two.** The first needs nobody, because results are keyed by fingerprint and a fix produces a new result.

**Accepting a finding weakens the proof on purpose,** the same as overruling an issue, so only a person does it. On the core rung it cannot be recorded. The finding stays "awaiting disposition" and the person's merge stands for it.

**The status shows the count of findings judged "not a violation",** so such a result never looks the same as a clean one.

Example: a Challenge on `api-keys-are-never-disclosed` changes `Digest` in `ApiKeyOperations.cs` so that it stores the raw secret, and the tests in `ApiKeyStateTests.cs` still pass. That is finding 1. The author adds an assertion that the stored value differs from the presented secret, the next run is clean, and finding 1 is gone. A second finding comes from a changed log message. No Scenario speaks about that message, so the reviewer records "not a violation" with that reason.

**The group is named `work`, not `workflow`,** because no workflow definition exists anywhere, and the terms "work record" and "work log" already use the word.

### The bypass

**The bypass is the git host's own admin override.** The server is as critical as CI: when it is down, nobody merges. A person with admin rights on the git host can merge without the status. Azimuth does not prevent this. The server reports "merged without acceptance" afterwards, so a bypass cannot stay hidden.

Example: if the server runs in the same cluster it gates and that cluster is down, the fix that restores the cluster could not be accepted without a bypass.

## Open points

This part lists everything that is not settled, so that nothing is lost between discussions.

### Not discussed yet

| Topic | Note |
| --- | --- |
| The hosted product | Organizations, sign-up, billing, shared evidence about configurations |
| The authoring process | Initiatives, chains of changes, follow-up obligations |
| Server features | The pages in detail, the full list of rights, how long records are kept |
| Intent | Scenarios written by an analyst in the model's own form, and a link from a Requirement back to its source |

### Open decisions

| Question | Part |
| --- | --- |
| The vocabulary of rules, and Datalog as its meaning | Structure |
| A middle step: an input provider that reads only build files (`.csproj`, `Cargo.toml`, `package.json`) and checks the mapping from components to areas | Change tracking |
| Whether a project may declare an area "not an input", with lint checking that it holds no code. It touches the rule that a hand-written list never narrows an input | Change tracking |
| How to prove that a place called `public` is truly outside | Running |
| Which environment facts a suite declares | Results |
| How the server supplies the model to the CI of a code repository | Release |
| What follows a fail on a running system | Release |
| Tests that write data into production | Release |
| The route collision validation of the start-up guard | Structure |
| Whether lint compares the settings that a component maps in its context library with the settings that its code reads. It needs joins in the rule vocabulary | Structure |
| Whether the harness log records the settings and tables that a test uses, as a cross-check of the resource finders. Most setting reads happen when the host starts, not during a test | Structure |
| The shim, the program per component that reports for a component. Its shape is not agreed yet | Release |

Two things are not designed yet. The first is a Check that reads a live system read-only, such as the settings of a repository or the access rules of a cluster. The second is a home for a rule that spans several projects, such as "no credential of one project reaches another".

The answer on the sources of a reference graph now stands in What a graph builder gives the core.

### Unmeasured

| Number | Why it matters |
| --- | --- |
| Real duration of each suite in a real project | Sets lane time limits and the referee period |
| Cost of isolation in CI | It is always on there |
| Cost of serial runs for recording per test | Decides whether coverage is worth building |
| Duration of mutation on component tests with a database container | Decides how often Challenges can run |
| How many Checks mix tests with different reported values | Each becomes a finding |

### Unverified

| Assumption | Part |
| --- | --- |
| A .NET tool gives coverage per test at acceptable overhead | Change tracking |
| Class-level selection beats method-level end to end, as published for Java | Change tracking |
| Each runner can list its tests together with their markers, for the comparison at a launch. Lint no longer depends on it | Stack support, Lint |

The answer on a .NET tool for the reference graph also stands in What a graph builder gives the core: a proof of concept of that builder found 1,094 units, with 3.0 s of loading.
