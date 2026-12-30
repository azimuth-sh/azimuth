# alpha.14, structure without planning: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 12 to 20 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. Each section of a step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer.

Status of this list: read and accepted by a person on 2026-12-28. On 2026-12-29 the person agreed to added and changed rows for design parts 6v to 6x, the warnings in text output, SIGHUP, source paths, the step 18 skill text and step 20b.

## Field names and values this list proposes

The design leaves these to the step that builds them. Each is a proposal for the maintainer to accept.

**`graph-1`**, one document for each area that has a builder:

| Field | Holds |
| --- | --- |
| `format` | `graph-1` |
| `builder` | `name` and `version` |
| `errors` | the keys that only this builder reads and refuses, each with `file`, `line` and `message`. An entry stops the command as a reading error, with status 2 |
| `units` | `name`, `kind`, `role`, `files`, where each entry holds the `file` and the `first_line` and `last_line` of the unit in it, and, only where the kind declares `reached_with`, `reached_with`: the names of the units of the type argument that the builder resolved, or, for a type argument of another area, its place as a `file` and a `line` |
| `unclaimed` | the files that the builder reads and no kind claims |
| `unreadable` | `file`, `reason` |
| `references` | `from`, `to` (unit names), or, for a reference into another area, `to_file` and `to_line` in place of `to`, `member`, which is absent where the reference names only a type, `registers`, which is `true` on a registering reference and absent otherwise, and the `file` and `line` of the place in the `from` unit |
| `implementations` | `unit` (the unit that implements), `interface` (the unit of the interface or base class), or, for an interface in another area, `interface_file` and `interface_line` in place of `interface`, `interface_type` (its full type name, which is compared with `discovered_through`), `members` (the member names, as in `references`), and the `file` and `line` of the declaration in `unit` that names the interface |
| `needs` | `unit`, `kind`, `address` with the component in front, `file`, `line` |
| `offers` | `unit`, `kind`, `address` without the component, `file`, `line`. The core adds the component of the area. It drops an offer of a library area, which has no component |
| `facts` | each declared fact and `package` by name, with rows of `unit` (none for a package), `file`, `line`, `columns` |

Paths start at the root of the repository. The core reads an absent list as empty, and computes `file_units` and `link` itself.

**`structure-units-1`** (`azimuth structure units --json`): `units`, each with `area`, `name`, `kind`, `role`, `files`, with `files` as in `graph-1`; `unclaimed`, each with `area`, `file`.

**`structure-facts-1`** (`azimuth structure facts --json`): `references`, `implementations`, `needs` and `offers`, each entry as in `graph-1` plus `area`, with the component in front of every address; `facts`, each name with its rows plus `area`; `unreadable`, each with `area`, `file`, `reason`.

**`rule` in `structure-lint-1`** for the findings of the core. A finding of a profile rule has the rule's id. A finding about a profile rule names that rule in `message`.

| Finding | `rule` |
| --- | --- |
| the core rule | `only-tests-apparatus-and-global-units-reference-an-operation` |
| a file with code units and test or apparatus units | `code-and-tests-stand-in-separate-files` |
| a file in a managed folder that no kind claims | `a-kind-claims-every-file` |
| unreached code | `code-is-reached-or-loaded` |
| unreached apparatus | `apparatus-is-reached-or-loaded` |
| a marker in a unit of a role other than test | `a-marked-test-stands-in-a-test-unit` |
| a `[[reads]]` pattern with no file | `a-reads-pattern-matches-a-file` |
| a `[[reads]]` reader that is no unit | `a-reader-is-a-unit` |
| a rule without planted cases | `an-enforced-rule-has-planted-cases` |
| a planted case that its rule does not report | `a-planted-case-is-reported` |
| a planted case that is not written | `a-planted-case-is-written` |

**Where a finding stands.** For a reference, the `from` end gives `file` and `line`. A finding about a whole unit has no `line`.

**`run-1` in the commit lane:** structure findings stand in the one `findings` list, with `kind` `structure`, plus `rule` and `stops_merge`.

## Step 12. The structure profile file, its attachment and its kinds

| Behavior | Quote from the design |
| --- | --- |
| A `repository.toml` whose `[[area]]` names a structure profile file under `profile` is read with no reading error | An entry may also hold `profile`, see Project topology. |
| The `profile` path is read from the root of the repository whose `repository.toml` holds it, also in a code repository | The value is the path of the profile file from the root of that repository, and the file lives there. |
| An area with no `profile` has no structure profile, and `azimuth lint` asks nothing of one | An area with no `profile` has no structure profile. |
| Two components that list one area with a `profile` are a reading error | **An area with a `profile` belongs to at most one component.** Two components that list such an area are a reading error |
| A `profile` in `repository.toml` that is not a text is a reading error | A `profile` that is not a text, or that names no file |
| A `profile` in `repository.toml` that names no file is a reading error | A `profile` that is not a text, or that names no file |
| Adding `profile` to an area of `repository.toml` is a change of class D in `azimuth change diff` | The areas in each `repository.toml` are class D too |
| An edit of a structure profile file is a change of class C in `azimuth change diff` | A structure profile, and the files of its planted cases |
| An edit of a file in the folder that a rule's `planted` names is a change of class C | A structure profile, and the files of its planted cases |
| A structure profile with `managed`, `link_kinds` and `extension_points` at its top is read with no reading error | **A structure profile is one TOML file.** |
| A `[builder]` table with a `command` is read with no reading error | the command that starts the graph builder |
| A key of `[builder]` that only the graph builder reads, such as `solution`, is no reading error of the core | the graph builder and the keys that only it reads |
| A `[[kind]]` with `name`, `role`, `match` and `unit_name` is read with no reading error | A kind has `name`, `role`, `match` and `unit_name`. |
| A `match` by a path pattern and a `match` by code are both read with no reading error | A match is by path or by code. |
| A `match` with `fn_attribute` is read with no reading error | Rust: by code, the modules that hold a function with one of these attributes |
| A `match` with `cfg_test` is read with no reading error | Rust: `true` for the modules that `#[cfg(test)]` gates |
| A `[[kind]]` with `reached_with` is read with no reading error | the type argument of the implemented interface or trait, whose unit reaches this one |
| A structure profile that is not TOML is a reading error | Text that is not TOML. |
| An unknown key at the top of a structure profile is a reading error | **An unknown key is a reading error.** |
| An unknown key on a kind, such as `discoverd_through`, is a reading error | **An unknown key is a reading error.** |
| A `[builder]` table with no `command` is a reading error | A missing required key. |
| A `[[kind]]` with no `name`, `role`, `match` or `unit_name` is a reading error | A missing required key. |
| A key of a structure profile with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A `role` that is not one of the eight roles is a reading error | A role that is not one of the eight. |
| `measuring = true` on a kind whose role is not apparatus is a reading error | `measuring = true` outside the role apparatus. |
| `discovered_through` on a kind whose role is neither operation nor setup is a reading error | `discovered_through` outside the roles operation and setup. |
| A `link_kinds` entry `route` is a reading error | A `link_kinds` entry that is `route` or `message`. |
| A `link_kinds` entry `message` is a reading error | A `link_kinds` entry that is `route` or `message`. |
| On a reading error in a structure profile `azimuth lint` reports it and ends with status 2 | a reading error, a wrong argument |
| On a reading error in a structure profile `azimuth status` prints it and nothing else | print the same message, do nothing else, end with failure |
| `azimuth lint` reports a side in a component's `sides` that no kind of the structure profile reading the component declares | A component side that the structure profile reading the component does not publish |
| A component whose `sides` are each declared by a kind of its structure profile gives no finding | Where a structure profile reads the component, its sides must be among those the profile publishes. |
| A structure profile whose `include` names concern files is read with them as one structure profile of the area | The core joins the structure profile and its concern files into one structure profile for the area, with one graph builder. |
| A concern file with kinds, facts, finders, `[[reads]]` entries and rules is read with no reading error | A concern file holds the kinds, facts, finders, `[[reads]]` and rules of one concern |
| A path under `include` is read from the root of the repository | **Every path in a structure profile starts at the root of the repository,** as in a discovery. |
| A component side that only a kind of a concern file declares gives no finding | The sides that a structure profile publishes are the values that its kinds declare, and no other list names them. |
| The further link kinds of a structure profile are those of its own `link_kinds` and of its concern files | The lists `link_kinds` and `extension_points` join across the files. |
| An `include` path that names no file is a reading error | An `include` path that names no file. |
| A kind name in two files of one structure profile is a reading error | Two kinds with one name in one structure profile, in one file or in two. |
| A kind name that stands twice in one file is a reading error | Two kinds with one name in one structure profile, in one file or in two. |
| A rule id in two files of one structure profile is a reading error | A kind name or a rule id in two of the files is a reading error, so no file overrides another. |
| `managed` in a concern file is a reading error | **Only the structure profile holds `managed`, `[builder]` and `include`.** |
| A `[builder]` table in a concern file is a reading error | Each of them in a concern file is a reading error |
| `include` in a concern file is a reading error | so a concern file includes no other file |
| An unknown key in a concern file is a reading error | **An unknown key is a reading error.** |
| An edit of a concern file is a change of class C in `azimuth change diff` | A concern file of a structure profile |

| Replaces | In |
| --- | --- |
| Besides the two keys a `repository.toml` holds only `[[area]]` entries, each with `name` and `mounts` | `several-repositories.md` |

| Removed | From | Why |
| --- | --- | --- |
| It resolves no structure unit and reads no profile | `1.md` | The quoted sentence speaks of the first increment. In alpha.14 `azimuth lint` reads the structure profiles. |

## Step 13. The structure profile's rules and finders

| Behavior | Quote from the design |
| --- | --- |
| A `[[rule]]` with `id`, `says` and one of `forbidden`, `required` and `allowed` is read with no reading error | **A rule states its verdict with exactly one of `forbidden`, `required` and `allowed`.** |
| A rule with two of `forbidden`, `required` and `allowed` is a reading error | Two of them, or none, is a reading error. |
| A rule with no `level = "review"` and none of the three is a reading error | Two of them, or none, is a reading error. |
| A rule with `level = "review"`, `says`, `author_guide` and `reviewer_guide` and no verdict is read with no reading error | It has `says`, `author_guide` and `reviewer_guide` and no verdict. |
| A rule with `level = "review"` and a verdict is a reading error | A rule with `level = "review"` that has one of them, or `planted`. |
| A rule with `level = "review"` and `planted` is a reading error | A rule with `level = "review"` that has one of them, or `planted`. |
| A rule with `level = "review"` and no `author_guide` is a reading error | A missing required key. |
| A rule with `level = "review"` and no `reviewer_guide` is a reading error | A missing required key. |
| A `[[rule]]` with no `id` or no `says` is a reading error | A missing required key. |
| A `level` other than `warn` or `review` is a reading error | A `level` other than `warn` or `review`. |
| Two rules with one id in one structure profile are a reading error | Two rules with one id. |
| A rule with `applies_to` that names a kind, a role or a folder is read with no reading error | **A rule names where it applies with `applies_to`:** kinds, roles or managed folders. |
| A rule with the key `guide` is a reading error | **An unknown key is a reading error.** |
| A rule with the key `leaves` is a reading error | **An unknown key is a reading error.** |
| A rule with the key `fix` is a reading error | **An unknown key is a reading error.** |
| The same rule id in two files of one repository is a reading error | The same rule id in two files of one repository. |
| A concern file that several structure profiles include gives no reading error for its rule ids | A concern file that several structure profiles include counts once, so its rules keep their ids. |
| A verdict with the form `reference`, with `from` and `to`, is read with no reading error | **A rule of the structure profile that the core evaluates has one of two forms: `reference` and `fact`.** |
| A verdict with a form other than `reference` and `fact` is a reading error | An unknown key, selection form or value form. |
| A rule of one file that names a kind of another file of the structure profile is read with no reading error | A rule may name a kind of another file. |
| A `[[need]]` entry with `name`, one of `receiver`, `function`, `client`, `base` and `host`, and `guarded_by` is read with no reading error | A `[[need]]` entry picks out calls by their receiver type, function name, client name, base or host. |
| A `[[need]]` entry with `verb_argument` is read with no reading error | the position of the argument that holds the method, from 0 |
| A `[[need]]` entry with `verb_call` is read with no reading error | the call in the same chain whose first argument holds the method |
| A `[[need]]` entry with no `name` is a reading error | A missing required key. |
| A `[[need]]` entry with none of `receiver`, `function`, `client`, `base` and `host` is a reading error | A missing required key. |
| A `[[fact]]` with `name`, `select` and `columns` is read with no reading error | in a `[[fact]]` table with a call selection and columns |
| A selection of a `[[fact]]` in a form that the design does not list is a reading error | An unknown key, selection form or value form. |
| A column of a `[[fact]]` with a value form that the design does not list is a reading error | An unknown key, selection form or value form. |
| A `[[fact]]` with no `name`, `select` or `columns` is a reading error | A missing required key. |
| A `[[fact]]` named `file_units` or `package` is a reading error | A `[[fact]]` named `file_units`, `package`, `link` or `resource`. |
| A `[[fact]]` named `link` or `resource` is a reading error | A `[[fact]]` named `file_units`, `package`, `link` or `resource`. |
| A `[[resource]]` entry with `kind`, `edge`, `select` and `name` is read with no reading error | It picks out code with the selections of `[[fact]]` and names the argument that holds the name. |
| A `[[resource]]` entry with `kind`, `edge`, `files` and `keys` is read with no reading error | Or it picks out files with `files` and reads their keys with `keys`. |
| A `[[resource]]` entry with no `kind` or no `edge` is a reading error | A missing required key. |
| A `[[resource]]` entry with `select` and no `name`, or with `files` and no `keys`, is a reading error | A missing required key. |
| A `[[reads]]` entry with `files` and `by` is read with no reading error | It holds the pattern of the files and the unit. |
| A `[[reads]]` entry with no `files` or no `by` is a reading error | A missing required key. |
| A `planted` folder that leaves the repository is a reading error | A path of `planted` or `reads` that leaves the repository |
| A `reads` pattern that leaves the repository is a reading error | A path of `planted` or `reads` that leaves the repository |
| An unknown key in a `[[need]]` entry is a reading error | **An unknown key is a reading error.** |
| An unknown key in a `[[fact]]` entry is a reading error | **An unknown key is a reading error.** |
| An unknown key in a `[[resource]]` entry is a reading error | **An unknown key is a reading error.** |
| An unknown key in a `[[reads]]` entry is a reading error | **An unknown key is a reading error.** |
| An unknown key in a verdict table, such as in `reference`, `from` or `to`, is a reading error | **An unknown key is a reading error.** |
| An unknown key in `applies_to` is a reading error | **An unknown key is a reading error.** |
| An unknown key in the test of one column in `where` is a reading error | **An unknown key is a reading error.** |
| An unknown key inside a selection form, such as in `call` or `creation`, is a reading error | **An unknown key is a reading error.** |
| A key of a `[[rule]]` with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A key of a `[[need]]` entry with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A key of a `[[fact]]` entry with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A key of a `[[resource]]` entry with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A key of a `[[reads]]` entry with a value of the wrong TOML type is a reading error | A field of the wrong TOML type. |
| A `[[resource]]` entry with both `select` and `files`, or with neither, is a reading error | exactly one of `select` and `files` |
| A `reference` verdict with no `from` or no `to` is a reading error | A missing required key. |
| An `allowed` verdict over a fact with no `column` or no `values` is a reading error | A missing required key. |
| A verdict with both `reference` and `fact` is a reading error | a verdict holds `reference` or `fact` |
| A selection form without its required key, such as `creation` or `argument` with no `type`, `declaration` with no `implements`, `statements` with no `in_method` or `members` with no `of_type_named`, is a reading error | A missing required key. |
| A value form with `reads` and no `call_on` is a reading error | A missing required key. |
| An `edge` of a `[[resource]]` entry other than `defines` or `uses` is a reading error | An `edge` other than `defines` or `uses`. |
| An `address` of a `[[need]]` entry other than `path`, `glob` or `regex` is a reading error | An `address` other than `path`, `glob` or `regex`. |
| Two `[[fact]]` entries with one name in one structure profile, in one file or in two, are a reading error | Two facts with one name in one structure profile, in one file or in two. |
| A test in `where` of a column that the fact does not have, a built-in fact or a declared one, is a reading error | **A column that the fact does not have is a reading error.** |
| A `column` of an `allowed` verdict that the fact does not have is a reading error | A column in `where` or `column` that the fact does not have. |
| A `reference` verdict that holds `in_roles`, `where`, `column` or `values` is a reading error | A key of the other form of a verdict, such as `column` beside `reference`. |
| A `fact` verdict that holds `from` or `to` is a reading error | A key of the other form of a verdict, such as `column` beside `reference`. |
| A selection with two forms, such as `call` and `creation`, is a reading error | A selection with two forms, or a column with two value forms or two tests. |
| A column with two value forms is a reading error | A selection with two forms, or a column with two value forms or two tests. |
| A column with two tests in one table of `where`, such as `glob` and `not_in`, is a reading error | A selection with two forms, or a column with two value forms or two tests. |
| `above` with `below` on one column is one test, a range, and is read with no reading error | a number above or below a value |
| A test in `where` of `unit` or `file` over a declared fact is read with no reading error | **The columns of a declared fact are the keys of its `columns`, and `unit` and `file`.** |
| A test in `where` of `line` over a declared fact is a reading error | **The columns of a declared fact are the keys of its `columns`, and `unit` and `file`.** |
| A verdict whose `fact` names neither a declared fact nor a built-in fact is a reading error | **A rule over a fact that the structure profile does not declare and the core does not build in is a reading error.** |
| An unknown key inside a value-form table, such as `reads` beside `first_of`, is a reading error | **An unknown key is a reading error.** |

## Step 14. `azimuth structure guide`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure guide <area>` prints the kinds and the rules of the structure profile of that area | **`azimuth structure guide <area>...` prints the kinds and the rules of the structure profile of each area.** |
| With several areas `azimuth structure guide` prints the kinds and the rules of each | **`azimuth structure guide <area>...` prints the kinds and the rules of the structure profile of each area.** |
| It lists the kinds and the rules of the concern files with those of the structure profile | The core joins the structure profile and its concern files into one structure profile for the area, with one graph builder. |
| It names the concern file of a rule that stands in one | A rule of a concern file also names that file. |
| It prints nothing from the structure profile of an area that it was not given | `azimuth structure guide` acts on the areas it names. |
| It lists each kind with its role | It lists each kind with its role and its path patterns, or says that the kind is matched by code. |
| It lists the path patterns of a kind that matches by path | It lists each kind with its role and its path patterns, or says that the kind is matched by code. |
| It says of a kind that matches by code that it is matched by code | It lists each kind with its role and its path patterns, or says that the kind is matched by code. |
| It prints a rule that has no `author_guide` | Then it prints every rule, also a rule with no `author_guide`. |
| It prints each rule with its id | A rule prints its id, its `says` and its `author_guide`. |
| It prints each rule with its `says` | A rule prints its id, its `says` and its `author_guide`. |
| It prints the `author_guide` of a rule that has one | A rule prints its id, its `says` and its `author_guide`. |
| It does not print the `reviewer_guide` of a rule | A rule prints its id, its `says` and its `author_guide`. |
| A rule with `level = "review"` is printed with its `author_guide` | It guides and is judged, and it is not checked. |
| The rules stand in groups for each kind, each role, each folder and the whole area | **The rules stand in groups: each kind, each role, each folder, and the whole area.** |
| A rule whose `applies_to` names a kind stands in the group of that kind | A rule stands in the group of each kind, role or folder that its `applies_to` names. |
| A rule whose `applies_to` names a role stands in the group of that role | A rule stands in the group of each kind, role or folder that its `applies_to` names. |
| A rule whose `applies_to` names a folder stands in the group of that folder | A rule stands in the group of each kind, role or folder that its `applies_to` names. |
| A rule with no `applies_to` stands in the group of the whole area | A rule with no `applies_to` stands in the group of the whole area. |
| Within a group the rules stand in the order of the structure profile | Within a group the rules keep their order in the profile. |
| Within a group the rules of the structure profile stand before those of its concern files, which follow the order of `include` | **The structure profile comes first, then its concern files in the order of `include`.** |
| The core rule that only tests, apparatus and global units reference an operation stands in the group of the role operation | **The core rules stand in the group of their role,** each with a `says` and an `author_guide` that the core holds. |
| The core rule is printed with a `says` and an `author_guide` that the structure profile does not hold | **The core rules stand in the group of their role,** each with a `says` and an `author_guide` that the core holds. |
| The core rule that a file holds no code together with tests stands in the group of the role test | `azimuth structure guide` prints each of them in the group of every role it judges |
| That rule also stands in the group of the role apparatus | `azimuth structure guide` prints each of them in the group of every role it judges |
| That rule also stands in the group of each code role | `azimuth structure guide` prints each of them in the group of every role it judges |
| The core rule that a kind claims every file in a managed folder stands in the group of the whole area | and the rule on unclaimed files in the group of the whole area |
| The core rule on unreached code stands in the group of the role operation | `azimuth structure guide` prints each of them in the group of every role it judges |
| The core rule on unreached code stands in the group of the role private | `azimuth structure guide` prints each of them in the group of every role it judges |
| The core rule on unreached code stands in the group of the role shared | `azimuth structure guide` prints each of them in the group of every role it judges |
| The core rule on unreached apparatus stands in the group of the role apparatus | `azimuth structure guide` prints each of them in the group of every role it judges |
| The core rule that a marked test stands in a unit of the role test stands in the group of the role test | the rule on markers in the group of the role test |
| An area that the project file does not declare is a wrong argument of `azimuth structure guide`, with status 2 | **An area that the project file does not declare, or no area at all, is a wrong argument.** |
| `azimuth structure guide` with no area is a wrong argument, with status 2 | **An area that the project file does not declare, or no area at all, is a wrong argument.** |
| For an area with no structure profile `azimuth structure guide` says that the area has none | For an area with no structure profile, the command says so and ends with 0. |
| For such an area the command ends with status 0 | For an area with no structure profile, the command says so and ends with 0. |
| An `applies_to` that names a kind the structure profile does not have is a reading error | **An `applies_to` that names nothing of the area is a reading error.** |
| An `applies_to` that names a role other than the eight is a reading error | An `applies_to` that names a kind the structure profile does not have, a role other than the eight, or a folder that is not managed. |
| An `applies_to` that names a folder that is not managed is a reading error | An `applies_to` that names a kind the structure profile does not have, a role other than the eight, or a folder that is not managed. |

## Step 15. Starting a graph builder, `structure units` and `structure facts`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure units` starts the program that `command` under `[builder]` names | **The core starts a graph builder as a command and reads one document from its output.** |
| The builder is started with the root of the repository as its working folder | **The core starts a graph builder at the root of the repository, with no shell.** |
| The command line of the builder reaches no shell, so a shell sign in it is passed to the program as text | **The core starts a graph builder at the root of the repository, with no shell.** |
| The command line of the builder is split on spaces into the program and its arguments | It splits the command line on spaces, as it does for an adapter. |
| The builder is started with `--root`, the root of the repository | It passes the root of the repository with `--root`, the profile with `--profile` |
| The builder is started with `--profile`, the structure profile of the area | the profile with `--profile`, the project file with `--project-file` |
| The builder gets one more `--profile` for each concern file, after the structure profile's, in the order of `include` | Each concern file of the profile gets its own `--profile` after it, in the order of `include` |
| The builder is started with `--project-file`, the project file | the project file with `--project-file` and the cache folder with `--cache` |
| The builder is started with `--cache`, the folder `.azimuth/graph/<area>/` of the worktree | **The cache of a graph builder lives in the worktree, in `.azimuth/graph/<area>/`.** |
| The builder is started with `--area <name>`, the name of the area | **The core also passes the name of the area with `--area`.** |
| A document whose format is not `graph-1` stops the command with status 2 | A document of another format stops the command with exit status 2. |
| `azimuth structure units` prints the units that the builder reports | prints the units the graph builder reports |
| `azimuth structure facts` prints the facts that the builder reports | prints the facts the graph builder reports |
| `azimuth structure facts` prints the references between units, each with the member used | references between units, with the member used |
| `azimuth structure facts` shows which references register an offer | references between units, with the member used, and which of them register an offer |
| `azimuth structure facts` prints the implementations of interfaces, each with its members | the implementations of interfaces, with their members |
| `azimuth structure facts` prints the needs and offers of units, each with its link `kind` | the needs and offers of units, each with its link `kind` |
| `azimuth structure facts` prints the rows of each declared fact | The structure profile declares which calls a graph builder records as facts |
| With two areas that each have a structure profile, the core starts both builders, and `azimuth structure units` prints the units of both | **Each code tree has one structure profile and one graph builder.** A project with several code trees has several graph builders, and links join their graphs. |
| Units of one name in two areas are both printed | The name of a unit is unique only inside an area |
| `azimuth structure facts` prints each file that the builder could not read, with the reason | it returns those facts plus the files it could not read, with the reason |
| `azimuth structure units --json` prints a `structure-units-1` document | prints the units the graph builder reports |
| Each entry of `units` in `structure-units-1` holds `area`, `name`, `kind`, `role` and `files` | prints the units the graph builder reports |
| `structure-units-1` lists under `unclaimed` each file that the builder names as claimed by no kind, with `area` and `file` | **The graph builder names the files that no kind claims, among the files it reads.** |
| `azimuth structure facts --json` prints a `structure-facts-1` document | prints the facts the graph builder reports |
| Each entry of `references` in `structure-facts-1` holds `area`, `from`, `to`, `member`, `file` and `line` | references between units, with the member used |
| An entry of `references` in `structure-facts-1` holds `registers` as `true` for a registering reference, and no `registers` otherwise | and which of them register an offer |
| Each entry of `implementations` in `structure-facts-1` holds `area`, `unit`, `interface`, `interface_type`, `members`, `file` and `line` | The graph builder reports each implementation with its members. |
| Each entry of `needs` and of `offers` in `structure-facts-1` holds `area`, `unit`, `kind`, `address`, `file` and `line` | the needs and offers of units, each with its link `kind` |
| A printed need and a printed offer carry the component in front of the address | the address carries the component in front |
| `structure-facts-1` holds under `facts` each fact name with its rows, each with `area`, `file`, `line` and `columns` | **A fact is a row of a relation,** which is a table with fixed columns. |
| Each entry of `unreadable` in `structure-facts-1` holds `area`, `file` and `reason` | it returns those facts plus the files it could not read, with the reason |
| The lists of `structure-units-1` and `structure-facts-1` are present and empty when there is nothing to list | **A list in a printed document is always present, and it may be empty.** |
| A key that the builder reports in `errors` of `graph-1` stops the command as a reading error, with status 2 | reports an unknown key that only it reads, and that is a reading error too |
| A `structure` command ends with status 2 when the program of a builder is missing | A `structure` command ends with status 2 when a builder is missing, ends with a failure or prints no document. |
| A `structure` command ends with status 2 when a builder ends with a failure | A `structure` command ends with status 2 when a builder is missing, ends with a failure or prints no document. |
| A `structure` command ends with status 2 when a builder prints no document | A `structure` command ends with status 2 when a builder is missing, ends with a failure or prints no document. |
| The message of such a failure names the structure profile and the fault | It names the structure profile and the fault. |
| For a missing builder of the CLI's own the message says how to install it | The CLI knows the install lines of its own builders, and for any other command it names only the missing program. |
| For any other missing builder the message names only the missing program | for any other command it names only the missing program |

## Step 16. Structure lint: verdicts, planted cases, managed folders and levels

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure lint` reports a reference to a unit of the role operation from another operation | Any other reference is a finding of structure lint. |
| It reports a reference to an operation from a unit of the role setup | **Only tests, apparatus and global units reference an operation.** |
| It reports a reference to an operation from a shared unit | Only tests, apparatus and global units reference an operation. |
| It reports a reference to an operation from a private unit | **Only tests, apparatus and global units reference an operation.** Any other reference is a finding of structure lint. |
| It reports a reference to an operation from a unit of the role other | Any other reference is a finding of structure lint. |
| A reference to an operation from a test gives no finding | **Only tests, apparatus and global units reference an operation.** |
| A reference to an operation from apparatus gives no finding | **Apparatus may reference an operation, because tests often prepare their state through the operations of the product.** |
| A reference to an operation from a global unit gives no finding | Only tests, apparatus and global units reference an operation. |
| A registering reference to an operation gives no finding of the core rule | **A registering reference is not a reference for the core rule.** |
| An operation that implements an interface of a shared unit gives no finding of the core rule | **For rules, an implementation is not a reference.** |
| A `reference` rule that forbids references from a shared unit to an operation gives no finding for an operation that implements a shared interface | The core rule and the rules of the form `reference` read only the references that the builder reports. |
| The core rule is evaluated for a structure profile that has no `[[rule]]` | **The core rules are always on.** A structure profile does not list them. |
| In a structure profile with no `[builder]` the core rule does not run | The rule needs a graph builder. Without one, it does not run. |
| A `forbidden` rule reports every match | every match |
| A `required` rule with `reference` reports each unit that matches `from` and references no unit that matches `to` | For a `reference` rule, it asks every unit that matches `from` to reference a unit that matches `to`. |
| A `required` rule with `fact` reports each row of the fact that does not meet `where` | For a `fact` rule, `required` asks every row of the fact to meet `where`. |
| An `allowed` rule with `reference` reports a reference from a unit that matches `from` to a unit that `to` does not name | a reference from a slice to a unit that the list does not name |
| An `allowed` rule over a fact reports each value of `column` that is not in `values` | **`allowed` over a fact names a `column` and its `values`.** |
| In an `allowed` rule over a fact, a row that `where` does not pick is not judged | In `allowed` over a fact, `where` picks the rows that are judged. |
| A reference that breaks one of two rules that speak about it is reported, also when the other allows it | **Rules have no order, and they combine by "and".** A reference must satisfy every rule that speaks about it, and no rule overrides another. |
| A reference to code outside the repository breaks no `reference` rule | A reference to code outside the repository, such as a framework type, is a reference to no unit and is not counted. |
| A test of one column in `where` compares it for equality or with a list | It tests equality, a list, a glob on a path, and a number above or below a value. |
| A `glob` test in `where` matches the path that the column holds | the column holds a path that matches the glob |
| An `above` or `below` test in `where` compares a number | a number above or below a value |
| A `not_in` test that holds a text reads the list of that name at the top of the structure profile | the column holds none of the values; a text names a list of the top level |
| An `outside_folder_of_file` test matches a path outside the folder of the row's file | the column holds a path outside the folder of the row's file |
| A `where` table with two column tests matches a row only when the row meets both | a row matches when it meets every test of one table |
| With `in_roles` a `fact` rule judges only the rows of units of those roles | only the rows of units of these roles |
| A rule over the built-in fact `file_units` reports a file that holds more units than the rule allows | `file`, `units`, which is a count, and `roles` |
| A rule over the built-in fact `package` reports a package of a project that the rule does not allow | `project` and `package` |
| Two units in one file give no finding when no rule of the structure profile asks for one unit per file | **"A file holds one unit" is a structure profile rule and not a core rule.** |
| A rule of a concern file is judged as a rule of the structure profile is | The core joins the structure profile and its concern files into one structure profile for the area, with one graph builder. |
| A `not_in` test that names `extension_points` reads the entries of the structure profile and of its concern files | The lists `link_kinds` and `extension_points` join across the files. |
| A rule runs only against the document of the builder of its own structure profile | A rule runs only against the document of its own builder. |
| A rule with `level = "review"` gives no finding of its own | A rule declared `level = "review"` has no enforcer |
| A rule with no `level` and no planted case is a finding that stops the merge, also with no managed folder | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| A rule with no `level` and no `planted` key is reported by `azimuth structure lint` | A rule without `level` and without planted cases is a finding of structure lint. |
| A rule with `level = "warn"` and no planted case gives no finding for the missing case | A rule without `level` and without planted cases is a finding of structure lint. |
| For each file under `planted`, structure lint writes the file at the path that its `azimuth-planted path=<path>` line names and runs the graph builder | Structure lint writes each planted case into the tree, runs the graph builder, and fails when the rule does not report it. |
| All planted cases stand in the tree in the same run of the builder | **Structure lint writes all planted cases at once and runs the graph builder one more time.** |
| `azimuth structure lint` with planted cases runs the builder one time more than the run that judges the tree | **Structure lint writes all planted cases at once and runs the graph builder one more time.** |
| After `azimuth structure lint` the tree holds no planted file | It removes them afterwards, also when it is stopped, so the tree ends as it started. |
| A stopped `azimuth structure lint` leaves no planted file | It removes them afterwards, also when it is stopped, so the tree ends as it started. |
| A finding at the path of a planted case is not listed and stops no merge | A finding at the path of a planted case counts only as the proof of its rule. |
| A planted case whose path already holds a file is a finding | A planted case whose path already holds a file is a finding, and it is not written. |
| The file at such a path is left as it was | A planted case whose path already holds a file is a finding, and it is not written. |
| A file of the `planted` folder whose first line names no path is a finding | So is a file of the folder whose first line names no path, or a path that leaves the repository. |
| A file of the `planted` folder whose first line names a path that leaves the repository is a finding | So is a file of the folder whose first line names no path, or a path that leaves the repository. |
| A planted case that is not written stops the merge also where no folder is managed | a planted case that its rule does not report or that is not written |
| A planted case that its rule does not report makes `azimuth structure lint` fail also where no folder is managed | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| A planted case that is not reported is a finding of `azimuth structure lint` | fails when the rule does not report it |
| A broken rule inside a managed folder ends `azimuth structure lint` with status 1 | A finding inside a managed folder fails it, and a finding outside only warns |
| A broken rule outside the managed folders is shown, and the command ends with status 0 | **Outside managed folders, a structure rule only warns:** its findings are shown, and they fail nothing. |
| A structure profile with no `managed` has no finding about code that stops a merge | **A team turns rules on folder by folder.** |
| With `managed = ["."]` a finding anywhere in the area stops the merge | `managed = ["."]` covers a whole area. |
| A broken rule with `level = "warn"` inside a managed folder is shown, and the command ends with status 0 | A rule declared `level = "warn"` only warns everywhere. |
| A rule whose `applies_to` names a role still judges a subject of another role that its verdict names | **`applies_to` places the guides of a rule, and it does not narrow the verdict.** |
| The `message` of a finding of a rule holds its `says` | **A finding of structure lint carries the rule's `says` and its `author_guide`.** |
| The `message` of a finding of a rule with an `author_guide` holds it | **A finding of structure lint carries the rule's `says` and its `author_guide`.** |
| The `message` of a finding of the core rule holds the `says` and the `author_guide` that the core holds | **The core rules stand in the group of their role,** each with a `says` and an `author_guide` that the core holds. |
| `azimuth structure lint --json` prints a `structure-lint-1` document whose `findings` each hold `rule`, `file`, `line`, `message` and `stops_merge` | `findings`, each with `rule`, `file`, `line`, `message` and `stops_merge` |
| The `rule` of a finding of a profile rule is the rule's id | `findings`, each with `rule`, `file`, `line`, `message` and `stops_merge` |
| The finding of the core rule has `rule` `only-tests-apparatus-and-global-units-reference-an-operation` | **Only tests, apparatus and global units reference an operation.** |
| The finding for a rule without planted cases has `rule` `an-enforced-rule-has-planted-cases`, and its `message` names the rule | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| The finding for a planted case that its rule does not report has `rule` `a-planted-case-is-reported`, and its `message` names the rule | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| The finding for a planted case that is not written has `rule` `a-planted-case-is-written`, and its `message` names the rule | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| The `file` of a finding about a rule of the structure profile is the structure profile, and its `line` is where the `[[rule]]` starts | The `file` of such a finding is the file where the entry stands, the structure profile or one of its concern files, and its `line` is the line where the entry starts. |
| The `file` of a finding about a rule of a concern file is that concern file, and its `line` is where the `[[rule]]` starts | The `file` of such a finding is the file where the entry stands, the structure profile or one of its concern files |
| A finding of a `reference` rule has the `file` and `line` of the reference in the `from` unit | `findings`, each with `rule`, `file`, `line`, `message` and `stops_merge` |
| A finding about a whole unit has a `file` of the unit and no `line` | **`line` is absent when a finding or a reading error concerns a whole file or a folder.** |
| With no finding, `findings` is an empty list | **A list in a printed document is always present, and it may be empty.** |
| `azimuth run --lane commit` runs `azimuth lint` and then `azimuth structure lint` | **The commit lane runs `azimuth lint`, then `azimuth structure lint`.** |
| A structure finding inside a managed folder makes the commit lane end with failure, also when `azimuth lint` passes | `azimuth lint` passes, `azimuth structure lint` reports the reference, and the merge stops. |
| A structure finding that only warns leaves the outcome of the commit lane unchanged | its findings are shown, and they fail nothing |
| In `run-1` of the commit lane a structure finding stands in `findings` with `kind` `structure` | **The commit lane runs `azimuth lint`, then `azimuth structure lint`.** |
| Such an entry of `run-1` holds `rule` and `stops_merge` | **The commit lane runs `azimuth lint`, then `azimuth structure lint`.** |
| `azimuth run` with no lane runs no structure lint | the local lane. No lint, apart from stopping on a reading error |
| `azimuth structure lint` with no finding that stops a merge ends with status 0 | Only `azimuth lint`, `azimuth structure lint`, `azimuth run` and `azimuth view check` judge the tree. |
| The text output of `azimuth structure lint` ends the line of a finding that only warns with `(warns only)` | **The text output of structure lint marks each finding that only warns.** |
| A finding that stops the merge has no such mark in the text output | The line of such a finding ends with `(warns only)` |
| The last line of the text output counts the findings and those that stop the merge | the last line counts the findings and those that stop the merge |
| SIGHUP during structure lint removes the planted cases | It removes them also on SIGHUP, which comes when its terminal goes away. |
| SIGHUP stops a running launch as SIGINT and SIGTERM do, and the CLI ends with a failure | The CLI does the same on SIGHUP, which comes when its terminal goes away. |

## Step 17. Structure lint: unreached code, links, mixed files, apparatus, `loads` and `[[reads]]`

| Behavior | Quote from the design |
| --- | --- |
| A `[[suite]]` with a list of files under `loads` is read with no reading error | **A suite names under `loads` the files its runner loads.** |
| A `loads` of the wrong TOML type is a reading error | A field of a `[[suite]]` of the wrong TOML type |
| `azimuth lint` reports a `loads` path that matches no file | A `loads` path that matches no file |
| A `loads` entry that is a pattern, such as `website/tests/stand-ins/**`, names every file it matches | **A `loads` entry is a pattern from the root of the repository that the suite's area names,** |
| A `loads` entry is read from the root of the repository, not from the suite's folder | as the suite's `path` and the mounts are |
| `azimuth structure lint` reports a file that holds a unit of a code role and a unit of the role test or apparatus | A file that holds units of a code role and units of the role test or apparatus is a finding of structure lint. |
| It reports a file in a managed folder that no kind claims | Inside a managed folder, a file that no kind claims is a finding of structure lint |
| The files it reports as claimed by no kind are the files that the builder names | **The graph builder names the files that no kind claims, among the files it reads.** |
| A file in a managed folder that the builder does not read gives no finding | A file that it does not read is no such finding. |
| A file outside the managed folders that no kind claims gives no finding | Outside managed folders, such a file is no finding |
| It reports a unit of the role operation in a managed folder that no link or reference reaches and no suite loads | A unit of the role operation, private or shared that no link or reference reaches and no suite loads is a finding of structure lint. |
| It reports such a unit of the role private | A unit of the role operation, private or shared that no link or reference reaches |
| It reports such a unit of the role shared | A unit of the role operation, private or shared that no link or reference reaches |
| A unit that a reference from a reached unit reaches gives no such finding | A reference reaches only from a unit that is reached itself |
| Units that reference only each other are each reported as unreached code | A reference reaches only from a unit that is reached itself, so units that reference only each other are all unreached code. |
| A unit that only an unreached unit references is reported as unreached code | A reference reaches only from a unit that is reached itself, so units that reference only each other |
| A unit that only a test references gives no unreached finding | Reach starts at tests, global units, units of the role setup, the units of the files that a suite loads, and the units that a discovery interface finds. |
| A unit that only a global unit references gives no unreached finding | Reach starts at tests, global units |
| A unit that only a unit of the role setup references gives no unreached finding, also when nothing references the setup unit | units of the role setup |
| A unit that only a unit of a file that a suite loads references gives no unreached finding | the units of the files that a suite loads |
| A unit that only a unit that a discovery interface finds references gives no unreached finding | and the units that a discovery interface finds |
| Two apparatus units that reference only each other are both reported as unreached apparatus | For apparatus, reach starts at tests and at the units of the files that a suite loads, so two apparatus units that reference only each other are both reported. |
| Apparatus that a test reaches through other apparatus gives no unreached apparatus finding | For apparatus, reach starts at tests and at the units of the files that a suite loads |
| Apparatus that only a file a suite loads imports, such as a helper of `playwright.config.ts`, gives no unreached apparatus finding | and at the units of the files that a suite loads, so two apparatus units |
| Apparatus that only a global unit references is reported as unreached apparatus | For apparatus, reach starts at tests and at the units of the files that a suite loads, so |
| An operation that only a registering reference reaches gives no unreached finding | that no link or reference reaches and no suite loads is a finding of structure lint |
| A private unit that implements a member that a reference with that member names gives no unreached finding, also when no reference names the unit | A call through an interface reaches each implementation of the called member, see The code part. |
| A private unit whose interface other units name only as a type is reported as unreached code | **A reference that names only an interface reaches no implementation.** |
| A unit is reported as unreached code when the only calls through its interface name a member that its implementation does not list | **A call reaches only the implementations that list the called member.** |
| A private unit whose only path is a call through a discovery interface is reported as unreached code | **The core does not follow the implementations of a discovery interface.** |
| An apparatus unit that implements a member of an apparatus interface that a test calls gives no unreached apparatus finding | For reach, a call through an interface counts as a reference to each implementation of the called member. |
| An apparatus unit whose only path is a call through an interface of a code role is reported as unreached apparatus | **An interface of a code role reaches no implementation of the role test or apparatus.** |
| A unit with `reached_with` whose type argument is a unit gives no unreached finding | That unit is reached through the type argument of its interface. |
| A unit with `reached_with` whose only path is a call of its interface is reported as unreached code | **The core does not follow an interface to a unit whose kind declares `reached_with`.** |
| A unit that a link from a reached unit reaches gives no such finding | A link reaches only from a reached unit too. |
| A unit that only a link from an unreached unit reaches is reported as unreached code | A link reaches only from a reached unit |
| A need and an offer of the same kind, component and address give a row of the fact `link` | A need meets an offer when the kind, the component and the address are the same. |
| A need and an offer of different kinds give no `link` row | A need meets an offer when the kind, the component and the address are the same. |
| A need and an offer of different components give no `link` row | A need meets an offer when the kind, the component and the address are the same. |
| A need and an offer of different addresses give no `link` row | A need meets an offer when the kind, the component and the address are the same. |
| A parameter in the offer's path matches a segment of the need's path | A parameter in the offer's path, such as `{id}`, stands for any one segment of the need's path. |
| A parameter in the offer's path does not match two segments | A parameter in the offer's path, such as `{id}`, stands for any one segment of the need's path. |
| A need and an offer of a kind from `link_kinds` are matched as a route is | the core matches every kind by kind, component and address |
| A `link` row holds `kind`, `address`, `from_component`, `from_side`, `to_component` and `to_side` | `kind`, `address`, `from_component`, `from_side`, `to_component`, `to_side` |
| The `from_side` of a `link` row is the `side` of the kind of the unit that has the need | A link end takes the side of the unit it comes from. |
| A rule that forbids `link` rows with `from_side = "browser"` and `to_component = "api"` reports such a link | This rule keeps browser code from calling `api` directly: |
| A unit whose file a suite names under `loads` gives no such finding | that no link or reference reaches and no suite loads |
| A unit of a kind that declares `discovered_through` gives no such finding | A unit of the role operation or setup may also be found through a discovery interface, with `discovered_through` on its kind. |
| A test, global or apparatus unit that nothing reaches is not reported as unreached code | Tests, global units and apparatus are never unreached code. |
| An operation that nothing reaches outside the managed folders is not reported as unreached code | Unreached code is found only inside managed folders. |
| It reports apparatus that nothing reaches and no suite loads | **Structure lint reports apparatus that nothing reaches and no suite loads.** |
| It reports a marker that stands in a unit of a role other than test | **Structure lint reports a marker that stands in a unit of a role other than test.** |
| The finding for such a marker has the `file` and `line` of the marker | The finding stands at the marker's file and line. |
| A marker in a unit of the role test gives no finding | A marked test stands in a unit of the role test. |
| It reports a marker in an apparatus unit of a file that also holds a test unit | **Structure lint reports a marker that stands in a unit of a role other than test.** |
| A marker in the test unit of such a file gives no finding | A marked test stands in a unit of the role test |
| It reports a marker in a file that no kind claims | A marker that stands in no unit, in a file that no kind claims or outside every unit of its file, is a finding too. |
| It reports a marker that stands outside every unit of its file | outside every unit of its file, is a finding too |
| A marker in a file that the graph builder does not read gives no finding | A marker in a file that the graph builder does not read gives no such finding. |
| Outside the managed folders such a marker is shown, and the command ends with status 0 | **Outside managed folders, a structure rule only warns:** its findings are shown, and they fail nothing. |
| Apparatus that a suite loads gives no such finding | apparatus that nothing reaches and no suite loads |
| It reports a `[[reads]]` pattern that matches no file | **Structure lint reports a pattern that matches no file, and a reader that is no unit.** |
| It reports a `[[reads]]` reader that is no unit | **Structure lint reports a pattern that matches no file, and a reader that is no unit.** |
| A `[[reads]]` pattern with no file stops the merge also where no folder is managed | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| A `[[reads]]` reader that is no unit stops the merge also where no folder is managed | **A finding about the structure profile itself stops the merge, wherever the profile stands.** |
| The `file` of a finding about a `[[reads]]` entry of the structure profile is the structure profile, and its `line` is where the entry starts | The `file` of such a finding is the file where the entry stands, the structure profile or one of its concern files, and its `line` is the line where the entry starts. |
| The `file` of a finding about a `[[reads]]` entry of a concern file is that concern file, and its `line` is where the entry starts | The `file` of such a finding is the file where the entry stands, the structure profile or one of its concern files |
| The finding for a file that holds code and tests has `rule` `code-and-tests-stand-in-separate-files` | A file that holds units of a code role and units of the role test or apparatus is a finding of structure lint. |
| The finding for a file that no kind claims has `rule` `a-kind-claims-every-file` | Inside a managed folder, a file that no kind claims is a finding of structure lint |
| The finding for unreached code has `rule` `code-is-reached-or-loaded` | **Unreached code, a finding of the core.** |
| The finding for unreached apparatus has `rule` `apparatus-is-reached-or-loaded` | **Structure lint reports apparatus that nothing reaches and no suite loads.** |
| The finding for a marker in a unit of a role other than test has `rule` `a-marked-test-stands-in-a-test-unit` | A marker that stands in a unit of a role other than test, reported by structure lint |
| The finding for a `[[reads]]` pattern with no file has `rule` `a-reads-pattern-matches-a-file` | **Structure lint reports a pattern that matches no file, and a reader that is no unit.** |
| The finding for a `[[reads]]` reader that is no unit has `rule` `a-reader-is-a-unit` | **Structure lint reports a pattern that matches no file, and a reader that is no unit.** |
| A unit that only a reference from a reached unit of another area reaches gives no unreached finding | The core reaches each unit of the other area whose lines in `to_file` hold `to_line`. |
| A reference into another area reaches a unit there whose area belongs to another component | The components of the two areas do not matter. |
| A reference into another area whose `to_line` two units of that area hold reaches both | The core reaches each unit of the other area whose lines in `to_file` hold `to_line`. |
| A unit of another area is reported as unreached code when the `to_line` of the only reference into it lies outside its lines | The core reaches each unit of the other area whose lines in `to_file` hold `to_line`. |
| A reference into a file of an area that no structure profile reads gives no finding | **A reference into a file that no graph covers reaches no unit.** |
| The core rule reports a unit that references an operation of another area | The core rules read the references across areas too. |
| A rule of the form `reference` does not report a reference into another area | **A rule of the form `reference` reads only the references between units of its own area.** |
| `azimuth structure facts --json` shows `to_file` and `to_line` of a reference into another area | with `to_file` and `to_line` in place of `to` |
| A call through an interface member reaches an implementation whose `interface_file` and `interface_line` lie in another area | The core counts the implementation for each unit of the other area whose lines in `interface_file` hold `interface_line`. |
| A unit is reached through a `reached_with` type argument of another area that is written as a file and a line | A type argument of another area under `reached_with` is written the same way, as a file and a line. |
| An implementation of an interface of another area that a reached call of that interface reaches is not reported as unreached code | **An implementation of an interface in another area names the place of the interface.** |
| `azimuth structure facts --json` shows `interface_file` and `interface_line` of an implementation of an interface in another area | The builder writes `interface_file` and `interface_line` in place of `interface`. |

## Step 18. The `azimuth-change` skill text

Rows of prose: a person reads the text, and one test compares the whole text with what that person accepted.

| Behavior | Quote from the design |
| --- | --- |
| Step 2 says that a capability is a folder under `azimuth/capabilities/` | **A capability is a folder under `azimuth/capabilities/`, at any depth.** |
| Step 2 says that a Requirement of a capability and its Scenarios speak about the system as somebody outside it meets it | A Requirement of a capability and its Scenarios speak about the system as somebody outside it meets it |
| Step 2 says that a Requirement stands in a capability when it is product intent and in a mechanism when it is engineering intent | **A Requirement in a capability is product intent. A Requirement in a mechanism is engineering intent.** |
| Step 2 says that a mechanism is a folder `azimuth/mechanisms/<name>/` with the files of a capability | **A mechanism is a folder `azimuth/mechanisms/<name>/`, with the same files as a capability.** |
| Step 2 says that a Requirement whose promise a pattern already holds is a use: it names the pattern with `Pattern: <name>`, fills each term with a `Fill:` line, and only adds its own prose, declarations and Scenarios | Under its heading stand `Pattern: <name>`, a line `Fill: <term>. <what it is here>` for each term of the pattern, the use's own prose, its declarations and its own Scenarios. |
| Step 2 names `intent.md` as the file of the Requirements and Scenarios | what must hold |
| The skill names `Review: required` in `verification.md` as the declaration that asks for a review | A review is declared as `Review: required`, in `verification.md`. |
| Step 2 says that the change needs a plan when a Requirement that it adds or changes has a required review | A change needs a plan when a Requirement that it adds or changes has a required review |
| It says that the plan covers the whole change, also what is built for a Requirement whose review is not required | A plan covers the whole change, also what the change builds for a Requirement whose review is not required |
| It names what the plan holds at the stop: the proposed choices, the units to add, change or delete, and the migration steps | At that stop the plan holds the proposed choices, the units to add, change or delete, and the migration steps |
| It says that a question with an answer becomes a proposed choice, and that a question with no answer leaves no line | A question with an answer becomes a proposed choice in the plan. A question with no answer leaves no line. |
| Step 3 tells the agent to move a proposed choice into `realization.md` only when the finished code follows it | It moves to `realization.md` only if the finished code follows it. |
| Step 3 says that `realization.md` stands in the folder of the capability, beside `intent.md` | README.md, intent.md, realization.md and verification.md |
| Step 3 says what `realization.md` holds: the heading of the Requirement again, its roots, and its choices with their reasons, where a root marks where the realization starts | A root marks where the realization of a Requirement starts. |
| Step 3 says that a choice is written `- Choice:` followed by what was chosen, with its reason in the lines under it | A choice is written `- Choice:` followed by what was chosen, with its reason in the lines under it. |
| Step 3 says that an entry of `realization.md` names a mechanism that the code relies on with `Mechanism: <name>` | a mechanism that the code relies on, see Mechanisms |
| Step 4 tells the agent to name every proposed choice that the finished code does not follow, and to say why | At the hand over the agent names every proposed choice that the finished code does not follow, and says why |
| Step 4 tells the agent that a proposed choice for a Requirement whose review is not required also moves to `realization.md` when the finished code follows it | A choice for such a Requirement moves to `realization.md` too, when the finished code follows it, and no review guards it there |
| The skill says that every session that writes a plan or code runs `azimuth structure guide` for the areas that the change touches, before it starts | **Every session that writes a plan or code runs `azimuth structure guide` for the areas that the change touches, before it starts.** |
| Step 2 tells the agent to run `azimuth structure guide` before it writes the plan | The `azimuth-change` skill says so in the Intent step, before the plan, and at the start of the Build. |
| Step 3 tells the agent to run `azimuth structure guide` at the start of the Build | The `azimuth-change` skill says so in the Intent step, before the plan, and at the start of the Build. |
| It says that a session that took over the change after the Intent stop runs the command again | A session that took over the change after the Intent stop has not read the guide, so it runs the command again. |
| The skill asks for each part of a proposal under a heading of its own, with the part's name | Each part stands under a heading of its own, with the part's name. |
| Step 2 says that each Scenario of the pattern gets a Check of the use's own, with its own id and `Suite:`, and that a Check with no prose takes the pattern's claim | with its own id and its own `Suite:`. A Check with no prose takes the pattern's claim. |
| Step 2 says that a required review may be declared under the Requirement, at the top of its capability or of a capability above, or come from its pattern | The `Review: required` may stand under the Requirement, at the top of its capability or of a capability above, or come from its pattern. |

| Replaces | In |
| --- | --- |
| Step 2 says that a Requirement and its Scenarios speak about the system as somebody outside it meets it | `2-follow-up.md` |
| Step 2 says that the change needs a plan when a Requirement that it adds or changes declares `Realization:` | `2-follow-up.md` |
| It says that the plan covers the whole change, also what is built for a Requirement that declares no `Realization:` | `2-follow-up.md` |
| It names what the plan holds at the stop: the proposed decisions, the units to add, change or delete, and the migration steps | `2-follow-up.md` |
| It says that a question with an answer becomes a proposed decision, and that a question with no answer leaves no line | `2-follow-up.md` |
| Step 3 tells the agent to move a proposed decision into `realization.md` only when the finished code follows it | `2-follow-up.md` |
| Step 3 says where `realization.md` stands: beside `specification.md`, in the folder of the module | `2-follow-up.md` |
| Step 3 says what `realization.md` holds: the heading of the Requirement again, its roots, and its decisions with their reasons, where a root marks where the realization starts | `2-follow-up.md` |
| Step 4 tells the agent to name every proposed decision that the finished code does not follow, and to say why | `2-follow-up.md` |
| Step 4 tells the agent to name a proposed decision that served a Requirement with no `Realization:` as archived with the plan | `2-follow-up.md` |

## Step 19. The command adapter

| Behavior | Quote from the design |
| --- | --- |
| A suite with `adapter = "azimuth command-adapter"` is run by the command adapter | **The project file names the command adapter as `adapter = "azimuth command-adapter"`.** |
| A suite that uses the command adapter runs with nothing installed beside the CLI | The core starts the CLI itself with that verb, so the adapter always has the CLI's version. |
| `azimuth run` runs an executable file in the suite's folder that carries the marker of an owed Check | It runs every executable file in its suite's folder that carries a marker. |
| The run request holds `marker`, the suite's marker form, beside `marker_key` | The request gains `marker`, the marker form, beside `marker_key`. |
| A suite whose marker form is its own, such as `-- Check: <id>`, has its files found by that form | **The command adapter finds its tests by the suite's marker form, as lint does.** |
| An executable file with a marker in a subfolder of the suite's folder is run | The adapter looks in the subfolders of the suite's folder too, because lint reads the markers there. |
| A file with a marker that is not executable is not run | It runs every executable file in its suite's folder that carries a marker. |
| An executable file with no marker is not run | **A test without a marker does not exist for Azimuth.** |
| The marker of such a file is a comment line in the file | Where a runner has no tags, it is a comment line in the file. |
| A file runs with the suite's folder as its working folder | **A file runs in the suite's folder, with no arguments.** |
| A file runs with no arguments | **A file runs in the suite's folder, with no arguments.** |
| A file that ends with exit code 0 gives a passed test | 0 is passed, 2 is not run, and any other code is failed |
| A file that ends with exit code 2 gives a test that is not run, and its Check is not passed | 0 is passed, 2 is not run, and any other code is failed |
| A file that ends with any other exit code gives a failed test | 0 is passed, 2 is not run, and any other code is failed |
| What a file that ended with 2 printed on standard output is the `reason` of its test in the adapter's report | When it exits with 2, what it printed on standard output is the `reason` of its test in the report, and the core puts that reason into the `detail` of the Check. |
| It is the `detail` of the Check | When it exits with 2, what it printed on standard output is the `reason` of its test in the report, and the core puts that reason into the `detail` of the Check. |
| What a file printed on standard error is not part of the reason, and it goes to the adapter's standard error | What a file prints on standard error goes to the adapter's standard error. |
| `azimuth run` lists one test for each file, also for a file with the markers of two Checks | One file is one test |
| A result of the command adapter records the CLI's version as the adapter's version | The adapter reports its version, which is stored with each result. |
| A result of the command adapter records the adapter's name `azimuth-command-adapter` | Its report names the adapter `azimuth-command-adapter`. |
| A file gets `AZIMUTH_CONTEXT` | **Each file gets `AZIMUTH_CONTEXT` and `AZIMUTH_READS`, as each test process of the adapter for `cargo test` does.** |
| A file gets `AZIMUTH_READS` | **Each file gets `AZIMUTH_CONTEXT` and `AZIMUTH_READS`, as each test process of the adapter for `cargo test` does.** |
| The reads that a file writes into the folder of `AZIMUTH_READS` are in the report | A file that starts the components it tests writes their reads into that folder. |
| The report holds the reads of a file that ran before the last one | The adapter collects the reads after the last file ends. |

## Step 20. Lint of proposals

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint` checks the proposal of a change folder at the top of `azimuth/changes/` | **Lint reads the proposals of the open changes, the folders at the top of `azimuth/changes/`.** |
| A proposal in `azimuth/changes/finished/` gives no finding | A finished change is not read again. |
| `azimuth lint` reports a copy in a change's `snapshots/` that differs from its origin | a copy in a change's `snapshots/` that differs from its origin |
| A copy that holds the same bytes as its origin, under the same path inside `snapshots/`, gives no finding | A copy is the whole file, unchanged, under the same path inside `snapshots/`. |
| The copy is compared with the file under the same path in `snapshots/` of the initiative whose map lists the change | The origin of a copy is the file under the same path in `snapshots/` of the initiative whose map lists the change, in `initiatives/` or in `initiatives/finished/`. |
| A copy that differs from its origin in an initiative under `initiatives/finished/` is reported | The origin of a copy is the file under the same path in `snapshots/` of the initiative whose map lists the change, in `initiatives/` or in `initiatives/finished/`. |
| A snapshot of a change with no initiative, which has no origin, gives no finding for a copy | A snapshot that only one change needs is taken into the folder of that change and nowhere else. |
| `azimuth lint` reports a path in the Sources part of a proposal that names no file | a path in the Sources part of a proposal that names no file |
| The path is read from the change folder | Such a path is written in backticks, from the change folder |
| A path in the Sources part that is not written in backticks is not checked | The Sources part is the text under the heading `Sources`, and a path there is a text in backticks that starts with `snapshots/`. |
| A backticked text with no `/` in the Sources part, such as a map row's name, is not checked | The Sources part is the text under the heading `Sources`, and a path there is a text in backticks that starts with `snapshots/`. |
| A path outside the text under the heading `Sources` that names no file gives no finding | The Sources part is the text under the heading `Sources`, and a path there is a text in backticks that starts with `snapshots/`. |
| A backticked route or address in the Sources part, such as `POST /api/payouts`, is not checked | A text such as `POST /api/payouts` or an address is no path. |
