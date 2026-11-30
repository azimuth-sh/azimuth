# Decision: every repository names the model repository and itself

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on a draft that kept `azimuth/repository` out of the model repository: "Shouldn't we have repository.toml in the model repo as well and move repo-specific parts there? Or doesn't the model have such parts?"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Every repository of a project holds `azimuth/repository.toml` with two keys: `model_repository`, the name of the repository that holds the model, and `name`, its own name. Nothing else.
- The model repository is the one whose `name` equals its `model_repository`. It alone holds `azimuth/project.toml`, which lists every repository as `[[repository]]` with `name` and `target`. The project file no longer has the key `model_repository`. This replaces the first line of the note `the-project-file-lists-repositories-and-each-area-names-its-own`.
- The name of the model repository stands for the project until a server gives a project an id of its own.
- When the CLI reads the model from a checkout, that checkout's `repository.toml` must name the same `model_repository`, and its project file must list this repository. Otherwise lint names both and stops.
- A project file in a repository that is not the model repository, and a model repository without a project file, are reading errors.
- The topology stays in the project file, because a Check names its suite, and lint in the model repository must check that name without the other checkouts.

Example: `payouts` holds `model_repository = "payouts"` and `name = "payouts"`, and the project file. `payouts-cli` holds `model_repository = "payouts"` and `name = "payouts-cli"`, and no project file.
