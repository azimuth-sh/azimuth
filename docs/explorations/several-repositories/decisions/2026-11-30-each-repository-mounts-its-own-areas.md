# Decision: each repository mounts its own areas

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "Shouldn't each repository list its own areas? Or would it hurt?"; on the area's name and repository in the project file and its mounts in its own repository's `repository.toml`: "Yes"; "So would each suite require its own area?"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The project file declares each area by `name` and `repository`, and holds no mounts.
- The `repository.toml` of the repository that an area names holds the area's mounts, as `[[area]]` with `name` and `mounts`, paths from that repository's root. Besides `model_repository` and `name`, a `repository.toml` holds only these. This replaces "Nothing else" in the note `every-repository-names-the-model-repository-and-itself`, and the place of the mounts in the note `the-project-file-lists-repositories-and-each-area-names-its-own`.
- An area in a repository's `repository.toml` that the project file does not declare for that repository, and an area that the project file declares for it with no entry in its `repository.toml`, are reading errors. Lint finds them in that repository, which reads the project file from its model checkout.
- Overlapping mounts, and a suite whose `path` lies outside the mounts of its area, are found in the repository that holds the mounts.
- An edit of the areas in a `repository.toml` is class D, as every edit of the project file is.
- Plain `azimuth init` writes the area's mounts into `repository.toml`. In a repository whose project file still holds mounts, it copies them into the new `repository.toml`, and lint then refuses `mounts` in the project file and names `repository.toml`. `azimuth init --model` writes the mounts into this repository's `repository.toml` and prints only the area's `name` and `repository` for the project file.

Example: `payouts-cli` holds `model_repository = "payouts"`, `name = "payouts-cli"` and an `[[area]]` `cli` with `mounts = ["."]`. The project file in `payouts` says only `name = "cli"` and `repository = "payouts-cli"`. When `payouts-cli` later splits `tools/` into an area of its own, the project file gains the name `tools`. When it only adds a folder to `cli`, nothing outside `payouts-cli` changes.
