# Decision: each repository lints its own files against its own areas

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on splitting one repository into several areas: "Split of one repository into several areas"; on what Azimuth does with them: "Just linting"; on each repository linting only its own files against its own areas, in these words: "Yes".

The agent's wording, agreed by the maintainer:

- Lint in a repository checks the files of that repository only: the committed ones and the new ones that git does not ignore. Each must lie under a mount of an area that names this repository. A file under no such mount is a finding.
- A mount of an area of this repository that matches no file in it is a finding.
- Two mounts of one repository that are the same, or one inside the other, are a reading error, as is a suite whose `path` lies outside the mounts of its area. Both follow from the project file's text, so they are found wherever it is read.
- Lint never checks the files of another checkout.

Example: an agent adds `tools/` to `payouts-cli`. Lint in `payouts-cli` reports it as in no area, so its commit lane fails. The change adds `tools` to the mounts of the area `cli` in the project file in `payouts`, and a person sees that edit.
