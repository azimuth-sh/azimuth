# Request: projects of several repositories

Date: 2026-11-30. Asked by: the maintainer.

The request came up after a project that Azimuth tracks decided that a second repository, which
holds a command-line tool written in Rust, joins its Azimuth project. Its model stays in the first
repository. Words in brackets replace names of that project.

The maintainer's words, in the order they were said:

- "Can we next turn to the Azimuth change for multi-repo support? I think we should support areas in the same change since one area cannot span multiple repos"
- Asked whether this change takes areas only as the link to repositories, or also the split of one repository into several areas: "Split of one repository into several areas. The [first repository] contains at least api, bff and web-app areas"
- After the agent said that today the core checks an area's mounts and keeps nothing of them, and asked what Azimuth should do with those areas once they are declared: "Just linting. Btw, there is also the `argocd` (`deployment`) area in [the deployment repository]"
- Asked what Azimuth should do in [the deployment repository]: "Just linting, the same as the other areas. How would you name that area?"
- On naming the area of [the deployment repository] `deployment`, after what its files are for and not after the tool that reads them, as the design's example already names it: "Yes"
- On the eight points the change decides (the project file's form, `azimuth/repository`, how a code repository finds the other checkouts, which branch is read in each, lint's two area rules across repositories, the pinned version in a code repository, the CI of a code repository, `azimuth init` in a code repository and the first split): "It is the list"
- On the project file taking form A (flat lists, `model_repository`, each area naming its repository, the single table `[repository]` no longer read and with no backward compatibility), in the words of the note `the-project-file-lists-repositories-and-each-area-names-its-own`: "Yes"
- On the draft `a-code-repository-names-the-model-repository-and-itself`, quoting its line "A repository holding both azimuth/project.toml and this file is a reading error.": "Shouldn't we have repository.toml in the model repo as well and move repo-specific parts there? Or doesn't the model have such parts?"
- After the agent agreed that every repository, the model one included, holds `azimuth/repository.toml`, proposed removing `model_repository` from the project file, and kept the topology in the project file because a Check names its suite, on the words of the note `every-repository-names-the-model-repository-and-itself`: "Yes"
- On each worktree naming its other checkouts in `.azimuth/checkouts.toml`, written by a person or an agent (form A), in the words of the note `each-worktree-names-its-other-checkouts`: "Yes"
- On the draft `the-cli-reads-each-checkout-as-it-is-and-says-what-it-read`: "So for a multi-repo change we would create a folder and create each repo worktree in it and it would work as long as we have relative paths in checkouts.toml?"
- After the agent said yes, that each code repository's worktree there needs its own file with the same line, and that folder names only have to match the paths: on the CLI reading each checkout as it is and printing what it read (form A), in the words of the note `the-cli-reads-each-checkout-as-it-is-and-says-what-it-read`: "Yes"
- After the agent said that it had written into that note a second example the maintainer had not seen, the folder that holds a worktree of each repository: "Keep"
- On each repository linting only its own files against its own areas (form A), in the words of the note `each-repository-lints-its-own-files-against-its-own-areas`: "Yes"
- On the draft `a-code-repository-takes-the-pin-from-its-model-checkout`: "Any person working on a project requires the model repo anyway, right? So it makes sense to use its version"
- After the agent said yes, except a person who only builds or tests that repository without Azimuth, on form A in the words of the note `a-code-repository-takes-the-pin-from-its-model-checkout`: "Yes"
- On the draft `a-code-repository-checks-out-the-model-in-its-own-ci`: "Would A work for a real-life microservices project where a team works with a bunch of microservices with no access to other?"
- After the agent said that A needs access to the model and never to other services, that a project is as wide as the set of people who can read its model, and that a project per team joins the others by contracts, on form A in the words of the note `a-code-repository-checks-out-the-model-in-its-own-ci`: "Yes"
- On `azimuth init --model <folder>` joining a code repository and printing what the model needs, the one area named after its repository, and lint reporting an unplaced folder once (form A), in the words of the note `init-joins-a-code-repository-and-prints-what-the-model-needs`: "Yes"
- On this change standing on the ladder of increments as "Before 3", after the adapter for `cargo test`: "Yes. So can we implement it now?"
- On the words of the note `several-repositories-come-before-increment-3`: "Yes"
- On the sixteen edits of `docs/design.md` that the agent drafted from the nine notes: "Yes"
- After the documents test showed that the accepted lists quote three replaced rows, on keeping those rows and adding the new rows beside them (A): "Yes"
- On ten sentences that answer the questions of the list of behaviors (how a project of one repository moves on with plain `azimuth init`, a wrong folder for `init --model`, the listing it does not ask for, the path it writes, the field `repositories` under `--json`, "not read here" in status, the install script's refusal on standard error with status 1, a deleted file, a suite's path, and the files of `azimuth/` under a mount): "Yes"
- After the agent said that the install script's row kept "as the CLI does", which the words it had shown left out: "Keep it"
- Reading the list of behaviors, quoting its row "In a repository with neither azimuth/repository.toml nor a project file, azimuth init starts a project": "Shouldn't the command support a flag to init a repository?"
- After the agent advised keeping plain `azimuth init` starting a project, because the mistake it guards against is cheap and a flag costs every new project a word: "Yes. Now about areas. Shouldn't each repository list its own areas? Or would it hurt?"
- On areas following B, the area's name and repository in the project file and its mounts in its own repository's `repository.toml`: "Yes"
- On the draft `each-repository-mounts-its-own-areas`, quoting its line on overlapping mounts and a suite's `path` outside the mounts of its area: "So would each suite require its own area?"
- After the agent said that an area can hold any number of suites, and that the rule asks only that a suite's folder lies inside the mounts of the area it names: on the words of the note `each-repository-mounts-its-own-areas`: "Yes"
- On the twenty-two edits of `docs/design.md` that the agent drafted from that note, with four repairs (the copy of mounts from a project file with the single table `[repository]`, a grammar fix, "the two mismatches of an area", and an empty `mounts` as a reading error): "Yes"
- Reading the list of behaviors, quoting its row "The model repository's own worktree needs no .azimuth/checkouts.toml": "Why?"
- After the agent's answer: "How would `azimuth run` work?"
- After the agent said that each repository plans and runs only the Checks of its own areas, and proposed rows and one sentence on a Check's coarse inputs: "Could we to run all suites of all repos with one command?"
- On this change taking B, `azimuth run --all`, which runs the Checks of this repository and of every repository that `.azimuth/checkouts.toml` names, each result in its own repository's store: "Yes"
- On the words of the note `run-all-runs-every-repository-it-can-see`: "Yes. The simital question is if we could lint the whole project?"
- On the words of the note `lint-all-lints-every-repository-it-can-see`: "Yes"
- "How would a repo know what suites it has? Always from the model repo including in CI?"
- After the agent said yes, and advised keeping suites in the model's project file because a Check names its suite and a new suite rarely comes without a change of the model: on suites staying in the model's project file: "Yes"
- On the words of the note `all-names-the-repository-of-each-entry`: "Yes"
- On the words of the note `all-reads-one-model-from-this-checkout`: "Yes"
- On the fifteen edits of `docs/design.md` that the agent drafted from the notes on `--all`, with the JSON example moved to follow the paragraph on text output: "Yes"
- Reading the list of behaviors: "Explain me why we specify branches for repositories?"
- After the agent explained `target` on each repository and the branch in the printed line: "Yes. I've read the list and it stands"
- During the build, on the tests session changing nine assertions of `init.rs` that check the single table `[repository]`, mounts in the project file and the two files init wrote, so that each reads the new form and keeps what it proves: "Yes"
- On A, the line for each repository read going to standard error, in the words "The line for each repository read goes to standard error, so standard output holds only the result: the lines the command printed before, or with `--json` exactly one document.": "Yes"
- On the list gaining the row "The line for each repository read goes to standard error", with the tests session adding its test and making the new tests read only standard error: "Yes"
- On three earlier tests of `runner_output.rs` that count the lines on standard error removing the line for each repository read before they count, so that each keeps its count of progress lines: "Yes"
- On going through the code session's five readings where the design is silent before the pull request, rather than settling them afterwards as rows: "1", which chose before the pull request
- On the design's example of `lint --all --json` showing `"file": "tools"`, with no slash, as the earlier finding about a suite folder does: "Yes"
- On "uncommitted changes" counting paths that are edited, new or deleted, as a run counts its edits, and none that git ignores, with the earlier test of empty key declarations committing its file in its setup and a new test for a new file: "Yes"
- On the quotes of the four rows under "The line for each repository read" following the changed sentence, and the list's status line saying so: "Yes"
- On an entry of `.azimuth/checkouts.toml` whose folder does not exist being an error that names the entry and its folder and ends with status 2, with a row in the design's table, a row in the list and the status line saying so: "Yes, it should"
- On `azimuth check run <id>` running a Check of another repository in that repository's checkout, its result going into that repository's store, and, with no checkout of that repository named, running nothing, naming the repository and the line to add and ending with status 2, with two sentences in the design, three rows in the list and the status line saying so: "Yes"
- On rewording that sentence, because a Check's suite is known only from a marker, so that with no marker read here and no entry the command names each repository not read that has suites, with the line to add for each, and the third row following it: "Yes"
- On the earlier test `launch_duration_excludes_slow_replay_of_large_held_output` removing the line for each repository read before it counts the bytes `X` on standard error, because the line prints a temporary folder whose random name may hold an `X`, with its assertion as it is: "Yes"
- On pushing `several-repositories` to the public repository and opening its pull request: "Yes"

This repository is built without Azimuth (`AGENTS.md`), so the exploration keeps its records in
`docs/explorations/several-repositories/` and not in `azimuth/initiatives/`. What it decides becomes
a change of `docs/design.md`, then a list of behaviors, as `AGENTS.md` says.

What the design says today:

- "One chain. A Check belongs to one suite. A suite belongs to one area. An area belongs to one
  repository. So no rule about repositories is needed."
- "Neither rule can fire while one area mounts the whole repository, so they are built in the
  increment that first needs a second area." (The rules: every file belongs to an area, and areas
  do not overlap.)
- "The form for a project of several repositories, and the format of `azimuth/repository`, are
  decided by the increment that first reads them."
- The part "Across repositories" says how one repository sees the rest of the project tree, how a
  change that spans repositories has one verdict, and that the model repository merges first.
