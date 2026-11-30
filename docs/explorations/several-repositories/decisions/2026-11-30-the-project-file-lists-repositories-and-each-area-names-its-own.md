# Decision: the project file lists its repositories, and each area names its own

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on the project file taking form A, flat lists in which each area names its repository, with the single table `[repository]` no longer read and no backward compatibility, in these words: "Yes".

The agent's wording, agreed by the maintainer:

- The project file names the repository that holds it and the model with `model_repository = "<name>"`, and lists every repository of the project as `[[repository]]`, each with `name` and `target`.
- Each `[[area]]` names its repository with `repository = "<name>"`. Its mounts are paths from that repository's root.
- An area naming no declared repository, a repository declared twice, and a `model_repository` that names no declared repository are reading errors.
- The single table `[repository]` is no longer read. Lint refuses it, and its message shows the new form.

Example: the payouts project has the repositories `payouts`, which holds the model, `payouts-cli` and `payouts-deploy`. Its area `cli` says `repository = "payouts-cli"` and mounts `["."]`. If the CLI later moves into `payouts`, only that line and the mounts change.
