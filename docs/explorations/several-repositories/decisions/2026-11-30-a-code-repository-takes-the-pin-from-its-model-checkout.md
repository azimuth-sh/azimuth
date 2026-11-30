# Decision: a code repository takes the pin from its model checkout

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "Any person working on a project requires the model repo anyway, right? So it makes sense to use its version"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The pin stays one line, `cli` in the model repository's project file. No other repository holds a copy.
- In a repository other than the model repository, the CLI and the install script read the pin from the project file of the model checkout that `.azimuth/checkouts.toml` names. The rules under another version hold there as in the model repository.
- The install script in a repository that holds `azimuth/repository.toml` and no project file never takes the latest release. Without the model repository's entry in `.azimuth/checkouts.toml`, it stops and prints the line to add, as the CLI does.
- With neither file, the install script takes the latest release, as it does today.

Example: in `payouts-cli`, `curl -fsSL https://azimuth.sh/install | sh` reads `payouts = "../payouts"`, finds `cli = "0.3.0"` in `../payouts/azimuth/project.toml`, and installs 0.3.0.
