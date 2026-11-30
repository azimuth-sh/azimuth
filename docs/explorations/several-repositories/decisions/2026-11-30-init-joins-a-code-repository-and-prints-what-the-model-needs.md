# Decision: init joins a code repository and prints what the model needs

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on `azimuth init --model <folder>` joining a code repository and printing what the model needs, the one area named after its repository, and lint reporting an unplaced folder once, in these words: "Yes".

The agent's wording, agreed by the maintainer:

- In a repository with neither `azimuth/repository.toml` nor a project file, `azimuth init` starts a project: it writes `repository.toml` with the repository's own name in both keys, and the project file with this repository, one area for all of it, and its suites.
- `azimuth init --model <folder>` joins a project: it reads the `repository.toml` of the model checkout in that folder, writes this repository's `repository.toml` and the model's line in `.azimuth/checkouts.toml`, and prints the `[[repository]]`, one `[[area]]` that mounts all of this repository, and its suites, for a person to add to the model's project file. It never edits the model checkout.
- The one area that init writes or prints is named after its repository.
- Splitting an area is a person's edit of the project file. Lint reports a folder in which no file is placed once, as that folder, and not file by file.

Example: in `payouts-cli`, `azimuth init --model ../payouts` writes `azimuth/repository.toml` and `payouts = "../payouts"`, and prints an area `payouts-cli` that mounts `["."]`, with the suite of its Cargo package, to be pasted into `../payouts/azimuth/project.toml`.
