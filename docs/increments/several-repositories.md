# Projects of several repositories: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point would be a question at the end. This list is built after the list of the first increment (`1.md`), whose `azimuth init`, project file, lint of areas and exit statuses it changes, after the list of the release (`release.md`), whose install script it changes, and after the list of the adapter for `cargo test`, whose rung the design puts before this one. A test of this rung shows each row on the sample repository, with a second sample repository beside it, or on the install script, and never on another project's names, paths or checkout. Several sentences of the design are not rows. The steps of the CI job for GitHub Actions are an example, and Azimuth ships no action or job for them. What the job decides, the branch of the model that it checks out and the credential it uses, happens outside the CLI and the install script, so no test of this rung can show it. The CI layout still gives rows for what the CLI and the install script do when two checkouts stand in one workspace. The sentences on the name of the model repository standing for the project until a server gives a project an id, and on the model repository's branch for an open change, belong to the server rung. The ladder row "Before 3" only orders the work. The design leaves no point open for this rung. Where the design does not say what a command does, the point is a question at the end and has no row.

Status of this list: read and accepted by a person on 2026-11-30. On 2026-11-30 the person agreed to one added row for one new sentence of the design. On 2026-11-30 the person agreed to the quote of four rows following one changed sentence of the design. On 2026-11-30 the person agreed to one added row for one new row of the design's table. On 2026-11-30 the person agreed to three added rows for two new sentences of the design.

## The file `azimuth/repository.toml`

| Behavior | Quote from the design |
| --- | --- |
| A repository's `azimuth/repository.toml` holds `model_repository` and `name` | Every repository holds `azimuth/repository.toml` with two keys: `model_repository`, the name of the repository that holds the model, and `name`, its own name. |
| The model repository holds `azimuth/repository.toml` too | `azimuth/repository.toml`, in every repository, the model repository too |
| A repository whose `name` equals its `model_repository` is the model repository, and it alone holds the project file | The model repository is the one whose `name` equals its `model_repository`. |
| The repository that lint, run and status read is the one that `repository.toml` names by `name` | `name`, its own name |
| A project file in a repository that is not the model repository is a reading error that names the repository | A project file in a repository that is not the model repository, a model repository with no project file |
| A model repository with no project file is a reading error that names the repository | A project file in a repository that is not the model repository, a model repository with no project file |
| A `model_repository` that names no repository the project file declares is a reading error that names both | A `model_repository` that names no declared repository |
| A `repository.toml` with a missing key is a reading error that names the file and the key | `azimuth/repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML |
| A `repository.toml` with a key besides the two is a reading error that names the file and the key | `azimuth/repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML |
| A `repository.toml` with a table besides `[[area]]` is a reading error that names the file and the key | `azimuth/repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML |
| A `repository.toml` that is not TOML is a reading error that names the file | `azimuth/repository.toml` with a missing key, a key besides the two or a table besides `[[area]]`, or text that is not TOML |
| Besides the two keys a `repository.toml` holds only `[[area]]` entries, each with `name` and `mounts` | Besides these two keys it holds only `[[area]]` entries, each with `name` and `mounts`, paths from that repository's root. |
| The mounts of an area are paths from the root of the repository whose `repository.toml` holds them | Besides these two keys it holds only `[[area]]` entries, each with `name` and `mounts`, paths from that repository's root. |
| An area in a repository's `repository.toml` that the project file does not declare for that repository is a reading error that names the area and the repository | An area in a repository's `repository.toml` that the project file does not declare for that repository |
| An area that the project file declares for a repository, with no entry in its `repository.toml`, is a reading error that names the area and the repository | An area that the project file declares for a repository, with no entry in its `repository.toml` |
| An `[[area]]` with an empty `mounts` is a reading error | An `[[area]]` with an empty `mounts` |
| Lint finds the two mismatches of an area in the repository whose `repository.toml` is concerned | Lint finds the two mismatches of an area in the repository whose `repository.toml` is concerned, because that repository reads the project file from its model checkout. |
| Lint in a code repository reads the project file for the mismatches from its model checkout | Lint finds the two mismatches of an area in the repository whose `repository.toml` is concerned, because that repository reads the project file from its model checkout. |
| The areas of this repository are declared by name in the project file and mounted in `repository.toml` | The areas of this repository are declared by name in the project file and mounted here. |
| A reading error ends the command with status 2 | a reading error, a wrong argument, `azimuth run` under a CLI version other than the pinned one, a missing common ancestor, a missing entry for the model repository in `.azimuth/checkouts.toml` |

## The project file of several repositories

| Behavior | Quote from the design |
| --- | --- |
| The project file lists a repository as `[[repository]]` with `name` and `target` | The project file lists every repository as `[[repository]]`, each with `name` and `target`, and each `[[area]]` names its own with `repository = "<name>"`. |
| An `[[area]]` names its repository with `repository = "<name>"` | The project file lists every repository as `[[repository]]`, each with `name` and `target`, and each `[[area]]` names its own with `repository = "<name>"`. |
| The project file holds no mounts | It holds no mounts. |
| `mounts` in the project file is a reading error that names `repository.toml` | the key is no longer read there. The message names `repository.toml` |
| The mounts of an area are in the `repository.toml` of the repository it names | The mounts of an area are in the `repository.toml` of the repository it names, as paths from that repository's root. |
| The single table `[repository]` is no longer read | The single table `[repository]` is no longer read. |
| The single table `[repository]` is a reading error | The single table `[repository]` |
| The message for the single table `[repository]` says that the table is no longer read | the table is no longer read. The message shows the new form: one `[[repository]]` for each repository and `repository = "<name>"` in each area |
| The message for the single table `[repository]` shows one `[[repository]]` for each repository and `repository = "<name>"` in each area | the table is no longer read. The message shows the new form: one `[[repository]]` for each repository and `repository = "<name>"` in each area |
| An area that names no declared repository is a reading error that names the area | An area that names no declared repository, a repository declared twice |
| A repository declared twice is a reading error that names the repository | An area that names no declared repository, a repository declared twice |
| Within one repository a folder mounted twice in `repository.toml` is a reading error | within one repository no folder is mounted twice, and no mount lies inside another. An overlap in the `repository.toml` that holds the mounts is a reading error. |
| Within one repository a mount inside another mount in `repository.toml` is a reading error | within one repository no folder is mounted twice, and no mount lies inside another. An overlap in the `repository.toml` that holds the mounts is a reading error. |
| Overlapping mounts are found in the repository that holds the mounts | Overlapping mounts, and a suite whose `path` lies outside the mounts of its area, are found in the repository that holds the mounts. |
| A suite whose `path` lies outside the mounts of its area is found in the repository that holds the mounts | Overlapping mounts, and a suite whose `path` lies outside the mounts of its area, are found in the repository that holds the mounts. |
| The same path mounted by areas of two different repositories is no overlap | within one repository no folder is mounted twice |
| A suite whose `path` lies outside the mounts of its area is a reading error | A suite whose `path` lies outside the mounts of its area is a reading error too |
| A suite whose `path` is counted from the root of the repository its area names | A suite's `path` is counted from the root of the repository its area names, as the mounts are. |
| A suite whose `path` lies inside the mounts of its area is read | A suite whose `path` lies outside the mounts of its area is a reading error too |

## `azimuth init` starts a project

| Behavior | Quote from the design |
| --- | --- |
| In a repository with neither `azimuth/repository.toml` nor a project file, `azimuth init` starts a project | In a repository with neither `azimuth/repository.toml` nor a project file, `azimuth init` starts a project. |
| Init writes `azimuth/repository.toml` with the repository's own name in both keys | It writes `repository.toml` with the repository's own name in both keys and one `[[area]]` that mounts all of the repository |
| The `repository.toml` init writes holds one `[[area]]` that mounts all of the repository | It writes `repository.toml` with the repository's own name in both keys and one `[[area]]` that mounts all of the repository |
| The area in the project file holds its `name` and `repository` only | The area in the project file holds its `name` and `repository` only. |
| Init writes the project file with this repository, one area for all of it, and its suites | and the project file with this repository, one area for all of it, and its suites |
| The one area init writes is named after its repository | The area is named after its repository. |
| The area init writes names its repository with `repository = "<name>"` | each `[[area]]` names its own with `repository = "<name>"` |
| The name is the last part of the remote's address, without `.git` | The name is the last part of the address, without `.git`. |
| With no remote the name is the name of the root folder | With no remote the name is the one of the root folder. |
| The name goes into `repository.toml` | The name goes into `repository.toml` and, in the model repository, into the project file. |
| The name goes into the project file | The name goes into `repository.toml` and, in the model repository, into the project file. |
| The target branch init writes is the remote's default branch as the clone already knows it | The target branch it writes is the remote's default branch as the clone already knows it. |
| With no remote the target is the current branch | With no remote it is the current branch. |
| On a detached head init ends with status 2 | on a detached head it ends with status 2 |
| In a repository that has `azimuth/repository.toml`, plain `azimuth init` refuses | In a repository that has `azimuth/repository.toml`, plain `azimuth init` refuses, because init never changes a file that exists. |
| A refused `azimuth init` changes no file | It never changes a file that exists. |
| In a repository with a project file and no `azimuth/repository.toml`, plain `azimuth init` writes `repository.toml` with the repository's own name in both keys | In a repository that holds a project file and no `azimuth/repository.toml`, plain `azimuth init` writes only `repository.toml`, with the repository's own name in both keys, and leaves the project file as it is. |
| In that repository init leaves the project file as it is | In a repository that holds a project file and no `azimuth/repository.toml`, plain `azimuth init` writes only `repository.toml`, with the repository's own name in both keys, and leaves the project file as it is. |
| Lint then refuses the single table `[repository]` of that project file and shows the new form | Lint then refuses its single table `[repository]` and shows the new form. |
| Init copies the mounts that the project file holds for the areas of this repository into the new `repository.toml` as `[[area]]` entries | Init copies the mounts that the project file holds for the areas of this repository, and for every area when the project file has the single table `[repository]`, into the new `repository.toml`, as `[[area]]` entries, and lint then refuses `mounts` in the project file and names `repository.toml`. |
| When the project file has the single table `[repository]`, init copies the mounts of every area into the new `repository.toml` | Init copies the mounts that the project file holds for the areas of this repository, and for every area when the project file has the single table `[repository]`, into the new `repository.toml`, as `[[area]]` entries, and lint then refuses `mounts` in the project file and names `repository.toml`. |
| Lint then refuses `mounts` in the project file and names `repository.toml` | Init copies the mounts that the project file holds for the areas of this repository, and for every area when the project file has the single table `[repository]`, into the new `repository.toml`, as `[[area]]` entries, and lint then refuses `mounts` in the project file and names `repository.toml`. |
| A command other than `azimuth init` and `--version` in a repository with neither file ends with status 2 | A command other than `azimuth init` and `--version` in a repository with neither file stops with status 2 and names both ways out |
| That command names `azimuth init` to start a project | `azimuth init` to start a project |
| That command names `azimuth init --model <folder>` to join one | `azimuth init --model <folder>` to join one |
| `--version` works in a repository with neither file | A command other than `azimuth init` and `--version` in a repository with neither file stops with status 2 and names both ways out |

## `azimuth init --model <folder>` joins a project

| Behavior | Quote from the design |
| --- | --- |
| `azimuth init --model <folder>` reads the `repository.toml` of the model checkout in that folder | It reads the `repository.toml` of the model checkout in that folder |
| It writes this repository's `repository.toml` with the model's `model_repository` and this repository's own name | writes this repository's `repository.toml` |
| It writes the model's line in `.azimuth/checkouts.toml` | and the model's line in `.azimuth/checkouts.toml` |
| The line maps the model repository's name to the folder of the model checkout | It maps a repository name to the folder of a local checkout of it |
| It prints the `[[repository]]` of this repository for a person to add to the project file of the model | prints the `[[repository]]`, one `[[area]]` with its `name` and `repository`, and its suites, for a person to add to the project file of the model |
| It prints one `[[area]]` with its `name` and `repository` | prints the `[[repository]]`, one `[[area]]` with its `name` and `repository`, and its suites, for a person to add to the project file of the model |
| The `repository.toml` it writes holds one `[[area]]` that mounts all of this repository | The `repository.toml` it writes holds one `[[area]]` that mounts all of this repository. |
| The printed area is named after this repository and names it with `repository = "<name>"` | The area is named after its repository. |
| It prints the suites of this repository | prints the `[[repository]]`, one `[[area]]` with its `name` and `repository`, and its suites, for a person to add to the project file of the model |
| It never edits the model checkout | It never edits the model checkout. |
| In a repository that already has `azimuth/repository.toml` it refuses | In a repository that already has `azimuth/repository.toml` it refuses, for the same reason. |
| A refused `azimuth init --model` changes no file | It never changes a file that exists. |
| A folder whose `azimuth/repository.toml` is missing is refused with status 2 | A folder whose `azimuth/repository.toml` is missing, or that is not the checkout of its own model repository, is refused with status 2, and nothing is written. |
| A folder that is not the checkout of its own model repository is refused with status 2 | A folder whose `azimuth/repository.toml` is missing, or that is not the checkout of its own model repository, is refused with status 2, and nothing is written. |
| When the folder is refused, nothing is written | A folder whose `azimuth/repository.toml` is missing, or that is not the checkout of its own model repository, is refused with status 2, and nothing is written. |
| Init does not ask the model's project file to list this repository | Init does not ask the model's project file to list this repository, because a person adds it after. |
| An absolute folder goes into `.azimuth/checkouts.toml` as it was given | The folder goes into `.azimuth/checkouts.toml` as it was given when it is absolute, and otherwise relative to the worktree's root. |
| A relative folder goes into `.azimuth/checkouts.toml` relative to the worktree's root | The folder goes into `.azimuth/checkouts.toml` as it was given when it is absolute, and otherwise relative to the worktree's root. |

## The file `.azimuth/checkouts.toml`

| Behavior | Quote from the design |
| --- | --- |
| A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml` | A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml`. |
| The file maps a repository name to the folder of a local checkout of it | It maps a repository name to the folder of a local checkout of it |
| A relative path in it is counted from the worktree's root | and a relative path is counted from the worktree's root |
| A relative path is counted from the worktree's root also when the command runs in a subfolder | and a relative path is counted from the worktree's root |
| The CLI never guesses a folder | The CLI never guesses a folder. |
| Without the entry of the model repository, every command except `azimuth init` and `--version` stops | required. Without it every command except `azimuth init` and `--version` stops and prints the line to add, `payouts = "<the folder of a checkout of payouts>"`, and ends with status 2 |
| It prints the line to add, with the model repository's name and a placeholder for the folder | required. Without it every command except `azimuth init` and `--version` stops and prints the line to add, `payouts = "<the folder of a checkout of payouts>"`, and ends with status 2 |
| It ends with status 2 | required. Without it every command except `azimuth init` and `--version` stops and prints the line to add, `payouts = "<the folder of a checkout of payouts>"`, and ends with status 2 |
| `azimuth init` and `--version` work without the entry | required. Without it every command except `azimuth init` and `--version` stops and prints the line to add, `payouts = "<the folder of a checkout of payouts>"`, and ends with status 2 |
| The model repository's own worktree needs no `.azimuth/checkouts.toml` | A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml`. |
| An entry of another repository is optional | optional. Without it the Checks of that repository's suites are listed as living there and not read here, and status says so, and status prints "not read here" beside each such Check |
| Without it the Checks of that repository's suites are listed as living there and not read here | optional. Without it the Checks of that repository's suites are listed as living there and not read here, and status says so, and status prints "not read here" beside each such Check |
| Without it status says so | optional. Without it the Checks of that repository's suites are listed as living there and not read here, and status says so, and status prints "not read here" beside each such Check |
| An entry whose folder's `repository.toml` names another repository is an error that names both | An entry whose folder's `repository.toml` names another repository, or another model repository |
| An entry whose folder's `repository.toml` names another model repository is an error that names both | An entry whose folder's `repository.toml` names another repository, or another model repository |
| Such an entry ends the command with status 2 | An entry of `.azimuth/checkouts.toml` whose folder's `repository.toml` names another repository, or another model repository. The message names both. The status is 2 |
| An entry whose folder does not exist ends the command with status 2 | an error that names the entry and its folder, and ends with status 2 |
| A checkout read as the model must name the same `model_repository` | its `repository.toml` must name the same `model_repository`, and its project file must list this repository. Otherwise lint names both and stops |
| A checkout read as the model must list this repository in its project file | its `repository.toml` must name the same `model_repository`, and its project file must list this repository. Otherwise lint names both and stops |
| When it does not, lint names both and stops | its `repository.toml` must name the same `model_repository`, and its project file must list this repository. Otherwise lint names both and stops |
| Such a lint ends with status 2 | a checkout whose `repository.toml` names another `model_repository`, or whose project file does not list this repository |
| The CLI reads the files of the model checkout as they stand in its folder, committed or not | The CLI reads the files of each other checkout as they are in its folder, committed or not |

## The line for each repository read

| Behavior | Quote from the design |
| --- | --- |
| Lint prints one line for each repository read | Lint, run and status print one line for each repository read |
| Run prints one line for each repository read | Lint, run and status print one line for each repository read |
| Status prints one line for each repository read | Lint, run and status print one line for each repository read |
| In a code repository the line is printed for the code repository and for the model checkout | Lint, run and status print one line for each repository read |
| The line has the repository's name and its folder | its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them: paths that are edited, new or deleted, as a run counts its edits, and none that git ignores. |
| The line has the branch the repository is on | its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them: paths that are edited, new or deleted, as a run counts its edits, and none that git ignores. |
| On a detached head the line has the commit | its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them: paths that are edited, new or deleted, as a run counts its edits, and none that git ignores. |
| The line says "uncommitted changes" when the repository has them | its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them: paths that are edited, new or deleted, as a run counts its edits, and none that git ignores. |
| When this repository is on a branch that the clone of the other checkout also has, and that checkout is on another branch, the line says so | When this repository is on a branch that the other checkout's clone also has, and that checkout is on another branch, the line says so. |
| That line is not a finding | It is not a finding. |
| With `--json` the document holds `repositories`, one entry for each repository read | With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. |
| Each entry of `repositories` holds the name and folder | With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. |
| Each entry holds the branch or the commit | With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. |
| Each entry says whether the repository has uncommitted changes | With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. |
| Each entry holds the branch it could have been on | With `--json`, the document holds the same facts in `repositories`: for each one its name, folder, branch or commit, whether it has uncommitted changes, and the branch it could have been on. |
| The line for each repository read goes to standard error | The line for each repository read goes to standard error, so standard output holds only the result: the lines the command printed before, or with `--json` exactly one document. |

## Lint checks the files of its own repository

| Behavior | Quote from the design |
| --- | --- |
| Without `--all`, lint checks the files of the repository it runs in | Without `--all`, lint checks the files of the repository it runs in, and no others. |
| The files are the committed ones | The files are the committed ones and the new ones that git does not ignore. |
| The files are the new ones that git does not ignore | The files are the committed ones and the new ones that git does not ignore. |
| A file that git ignores is not checked | The files are the committed ones and the new ones that git does not ignore. |
| A committed file that is deleted in the worktree is not checked | A committed file that is deleted in the worktree is not one of them. |
| `azimuth/repository.toml` is a file of its repository and lies under a mount | `azimuth/repository.toml` and the model in `azimuth/` are files of their repository like any other, so they lie under a mount too. |
| The model in `azimuth/` is a file of its repository and lies under a mount | `azimuth/repository.toml` and the model in `azimuth/` are files of their repository like any other, so they lie under a mount too. |
| Without `--all`, lint never checks the files of another checkout | Without `--all`, lint never checks the files of another checkout. |
| A file of this repository under no mount of an area that names this repository is a lint finding | a file of this repository under no mount of an area that names this repository is a lint finding |
| Lint reads the mounts of the areas from the `repository.toml` of this repository | It reads the mounts of the areas from the `repository.toml` of this repository, and the names of the areas from the project file of its model checkout. |
| Lint reads the names of the areas from the project file of its model checkout | It reads the mounts of the areas from the `repository.toml` of this repository, and the names of the areas from the project file of its model checkout. |
| A mount of an area of this repository that matches no file in it is a lint finding | A mount of an area of this repository that matches no file in it is a lint finding |
| A folder in which no file is placed is reported once, as that folder | A folder in which no file is placed is reported once, as that folder, and not file by file. |
| It is not reported file by file | A folder in which no file is placed is reported once, as that folder, and not file by file. |
| Lint in the model repository checks the suite that a Check names against the project file, without any other checkout | The topology stays in the project file, because a Check names its suite, and lint in the model repository must check that name without the other checkouts. |
| Lint in the model repository needs no entry of another repository in `.azimuth/checkouts.toml` | optional. Without it the Checks of that repository's suites are listed as living there and not read here, and status says so, and status prints "not read here" beside each such Check |
| `azimuth run --lane commit` in a code repository ends with status 1 when lint finds a file in no area | lint first, then every Check. Fails on a finding, a failed Check or an owed Check |

## `azimuth lint --all`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint --all` lints this repository and each repository named in `.azimuth/checkouts.toml` | `azimuth lint --all` lints, in any repository of the project, this repository and each repository named in `.azimuth/checkouts.toml`, each as its own lint would: its files against its own areas, and its markers against the model. |
| Each repository's files are checked against its own areas | `azimuth lint --all` lints, in any repository of the project, this repository and each repository named in `.azimuth/checkouts.toml`, each as its own lint would: its files against its own areas, and its markers against the model. |
| Each repository's markers are checked against the model | `azimuth lint --all` lints, in any repository of the project, this repository and each repository named in `.azimuth/checkouts.toml`, each as its own lint would: its files against its own areas, and its markers against the model. |
| Each finding names its repository | Each finding names its repository. |
| The command ends with status 1 when any repository has a finding | The command ends with status 1 when any repository has a finding. |
| A repository of the project with no entry is skipped | A repository of the project with no entry is skipped, and lint prints it as "not read here". |
| Lint prints a repository with no entry as "not read here" | A repository of the project with no entry is skipped, and lint prints it as "not read here". |
| Plain `azimuth lint` leaves the files of the repository that an entry names unchecked | Without `--all`, lint never checks the files of another checkout. |
| `azimuth lint --all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names | `--all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names, and not the `.azimuth/checkouts.toml` of another repository. |
| It does not read the `.azimuth/checkouts.toml` of another repository | `--all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names, and not the `.azimuth/checkouts.toml` of another repository. |
| The model is this repository's own, or the model checkout that this repository's `.azimuth/checkouts.toml` names | The model is this repository's own, or the model checkout that this repository's `.azimuth/checkouts.toml` names. |
| The markers of every repository it reads are checked against that one model | The markers of every repository it reads are checked against that model, and every suite runs under its pin. |
| Under `--all` each finding of `lint-1` has `repository`, the name of its repository | Under `--all` each finding also has `repository`, the name of its repository |
| The `file` of a finding is a path from the root of the repository its `repository` names | a path from the root of the repository that its `repository` names. Without `--all` it is a path from the root of this repository |
| Without `--all` the `file` of a finding is a path from the root of this repository | a path from the root of the repository that its `repository` names. Without `--all` it is a path from the root of this repository |
| The text output puts the repository's name before each finding of another repository | Under `--all` the text output puts the repository's name before each suite, Check and finding of another repository, |
| `--all` on `azimuth lint` widens the command to every repository that `.azimuth/checkouts.toml` names | `--all` on `azimuth run` and on `azimuth lint` widens the command from this repository to every repository of the project that `.azimuth/checkouts.toml` names. |

## Without `--all`, a repository plans only its own Checks

| Behavior | Quote from the design |
| --- | --- |
| A repository plans only the Checks of its own areas | A repository plans only the Checks of its own areas. |
| A Check of another area is listed as living there | A Check of another area is listed as living there. |
| A Check of another area is neither owed nor kept in this plan | It is neither owed nor kept in this plan. |
| Without `--all`, `azimuth run` plans and runs only the Checks of the areas of its own repository | Without `--all`, `azimuth run` plans and runs only the Checks of the areas of its own repository. |

## `azimuth run --all`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth run --all` runs the Checks that this repository plans | With it, any repository of the project runs the Checks that this repository plans and the Checks that each repository named in `.azimuth/checkouts.toml` plans |
| It runs the Checks that each repository named in `.azimuth/checkouts.toml` plans | With it, any repository of the project runs the Checks that this repository plans and the Checks that each repository named in `.azimuth/checkouts.toml` plans |
| Each runs in its own repository's folders | each in its own repository's folders, under the pin of the model |
| Each runs under the pin of the model | each in its own repository's folders, under the pin of the model |
| Each result goes into the local store of the repository that plans its Check | Each result goes into the local store of the repository that plans its Check, so status in either repository sees it. |
| Status in either repository sees each result | Each result goes into the local store of the repository that plans its Check, so status in either repository sees it. |
| A result of a Check of another repository goes into that repository's store | Under `azimuth run --all` a result of a Check of another repository goes into that repository's store |
| A result is not copied into the store of the repository that ran it | the store is the one place where a repository's results live. A result of `azimuth run --all` is not copied |
| Status reads the results of another repository from that repository's local store when an entry names its checkout | status reads it there when an entry of `.azimuth/checkouts.toml` names its checkout. |
| A repository of the project with no entry is skipped | A repository of the project with no entry is skipped, and the run prints it as "not read here". |
| The run prints a repository with no entry as "not read here" | A repository of the project with no entry is skipped, and the run prints it as "not read here". |
| `--all` belongs to the local lane | `--all` belongs to the local lane. |
| `azimuth run --lane commit --all` is a wrong argument | `azimuth run --lane commit --all` is a wrong argument too, because the commit lane judges one repository. |
| `azimuth run --lane commit --all` ends with status 2 | `--lane commit` with `--all` is a wrong argument and ends with status 2 |
| Under `--all` the command reads one model | Under `--all` the command reads one model, and goes one step. |
| Every suite runs under the pin of that model | The markers of every repository it reads are checked against that model, and every suite runs under its pin. |
| Under `--all` each entry of `suites` and of `checks` in `run-1` has `repository`, the name of the repository that plans it | Under `--all` each entry of `suites` and of `checks` also has `repository`, the name of the repository that plans it |
| The text output puts the repository's name before each suite of another repository | Under `--all` the text output puts the repository's name before each suite, Check and finding of another repository, |
| The text output puts the repository's name before each Check of another repository | Under `--all` the text output puts the repository's name before each suite, Check and finding of another repository, |
| `--all` on `azimuth run` widens the command to every repository that `.azimuth/checkouts.toml` names | `--all` on `azimuth run` and on `azimuth lint` widens the command from this repository to every repository of the project that `.azimuth/checkouts.toml` names. |
| `azimuth check run <id>` runs a Check of another repository in that repository's checkout | `azimuth check run <id>` runs a Check of another repository in that repository's checkout, and its result goes into that repository's store. |
| Its result goes into that repository's store | `azimuth check run <id>` runs a Check of another repository in that repository's checkout, and its result goes into that repository's store. |
| Without a marker read here and without an entry, it runs nothing, names each repository not read with the line to add, and ends with status 2 | When no repository read here marks the Check and `.azimuth/checkouts.toml` names no checkout of a repository that has suites, the command runs nothing, names each such repository with the line to add, and ends with status 2. |

## What the inputs of a Check are

| Behavior | Quote from the design |
| --- | --- |
| While the fingerprint is coarse, the inputs of a Check are its claim and every file of the repository its suite lives in | While the fingerprint is coarse, the inputs of a Check are its claim and every file of the repository its suite lives in. |
| An edit of a file of another repository leaves the stored result of a Check kept | A file of another repository is not an input until a build record names it. |

## The areas in `repository.toml` are class D

| Behavior | Quote from the design |
| --- | --- |
| A change that edits the areas in a `repository.toml` is of class D in `azimuth change diff` | The areas in each `repository.toml` are class D too, because they say which files an area holds. |

## The pin

| Behavior | Quote from the design |
| --- | --- |
| In a code repository the CLI reads the pin from the project file of the model checkout | In a repository that is not the model repository, the CLI reads the pin from the project file of the model checkout that `.azimuth/checkouts.toml` names. |
| A code repository holds no pin | No other repository holds a copy. |
| In a code repository a CLI of another version than the pin prints a warning in the reading commands and in lint | the reading commands and lint work and print a warning |
| In a code repository `azimuth run` under a CLI of another version than the pin refuses | `azimuth run` refuses, and prints the command that installs the pinned version |
| In a code repository the refusal prints the command that installs the pinned version | `azimuth run` refuses, and prints the command that installs the pinned version |
| In a code repository a CLI whose version equals the pin works | Its version equals the pin |

## The install script in a code repository

| Behavior | Quote from the design |
| --- | --- |
| In a code repository the script takes the version from the pin in the project file of the model checkout | in a repository that is not the model repository, from the model checkout that `.azimuth/checkouts.toml` names |
| It reads the pin at the root of the model checkout | at the root of the model checkout that `.azimuth/checkouts.toml` names, also when the script is started in a subfolder |
| It reads the pin at the root of the model checkout also when the script is started in a subfolder of the code repository | at the root of the model checkout that `.azimuth/checkouts.toml` names, also when the script is started in a subfolder |
| A relative path in `.azimuth/checkouts.toml` is counted from the code repository's root, also when the script is started in a subfolder | and a relative path is counted from the worktree's root |
| In a repository with `azimuth/repository.toml` and no project file the script never takes the latest release | the script never takes the latest release. |
| Without the model repository's entry in `.azimuth/checkouts.toml` the script stops | Without the model repository's entry in `.azimuth/checkouts.toml` it stops and prints the line to add, as the CLI does, on standard error, with status 1, as its other refusals do |
| Then it prints the line to add | Without the model repository's entry in `.azimuth/checkouts.toml` it stops and prints the line to add, as the CLI does, on standard error, with status 1, as its other refusals do |
| In a model repository the script reads the pin from `azimuth/project.toml` at the root of the git repository, also from a subfolder | `azimuth/project.toml` at the root of the git repository, also when the script is started in a subfolder |
| In a folder with neither `azimuth/repository.toml` nor a project file the script takes the latest release | the pin in the project file of the repository it is run in. With no project file, the latest release |
| The install line is the same in a code repository and in the model repository | A developer and a CI job use the same line, and the line does not change with an upgrade. |
| The pin stays the only place that names a version | The pin stays the only place that names a version. |

## Two checkouts in one workspace

| Behavior | Quote from the design |
| --- | --- |
| With the code repository in `payouts-cli` and the model in `payouts` inside one folder, `payouts = "../payouts"` in `.azimuth/checkouts.toml` names the model from the code repository's root | so `../payouts` is true from the code repository's root |
| With that line the CLI in the code repository reads the model in the sibling folder | The job writes the model repository's line into `.azimuth/checkouts.toml`, then runs the install line and `azimuth run --lane commit`, as the job of the model repository does. |
| With that line the install script in the code repository reads the pin from the sibling model checkout | The job writes the model repository's line into `.azimuth/checkouts.toml`, then runs the install line and `azimuth run --lane commit`, as the job of the model repository does. |
| With that line `azimuth run --lane commit` in the code repository runs lint first, then every Check | The job writes the model repository's line into `.azimuth/checkouts.toml`, then runs the install line and `azimuth run --lane commit`, as the job of the model repository does. |
| Two worktrees on one branch name, one of each repository, are read as they stand | The CLI reads the files of each other checkout as they are in its folder, committed or not |
| The line of a change's worktree for the model is read from `.azimuth/checkouts.toml` of the code repository's worktree | A worktree of a repository that is not the model repository names the model checkout in `.azimuth/checkouts.toml`. |

## Questions

- I read "each other checkout" in the sentence on reading files as they stand to include the model checkout of a code repository. Its suites' tests are not read at all, so the sentence gives rows only for files the CLI reads.
- The sentence that the line says so when the branches differ is shown with an example of a marker for an unknown Check. The row on that finding is dropped, because the only quote for it is an example. Whether lint reports such a marker as a finding is the older rule for unknown Checks.
- A reading error ends the command with status 2: the row quotes the whole exit-table cell, because no sentence says it only of the new errors.
- The `repositories` field of `--json` is not said to be in `lint --json` and `run --json` as well as `status --json`. The rows say "the document" and a test picks the commands that print one.
- The key names inside an entry of `repositories` are not given. The rows fix no key names.
- The design does not say what message an `[[area]]` with an empty `mounts` gets. The row says only that it is a reading error.
- The design says lint finds the two area mismatches "in the repository whose `repository.toml` is concerned", but not what the model repository's lint does for a code repository's area with no entry, since it does not read that checkout's `repository.toml` unless an entry names it. The rows fix only the code repository's side.
- The rows on init copying mounts say "the areas of this repository", and I read that as the areas whose `repository` is this repository's `name`.
- The design says the text output puts a repository's name before each entry "of another repository", so I read that entries of this repository carry no name. It does not say so. No row.
- The design says `--all` "goes one step" and does not say what a test can observe of it beyond the entries of `.azimuth/checkouts.toml` that are read. The row says only that one model is read.
- "While the fingerprint is coarse" is not tied to a version or a rung, so the row on the inputs holds for as long as the sentence stays. The row on an edit in another repository leaving a result kept assumes a Check of a suite whose repository has no other edit.
- The design does not say where "not read here" is printed for `lint --all` and `run --all` when `--json` is used. The rows say "prints it" and fix no field.
