# Azimuth Server

## Request

Design Azimuth Server while alpha.14 is being implemented. Build the open-source Rust server in `azimuth-sh/azimuth` and use Azimuth to track and verify its development. Work out the capabilities and their order in this initiative. Give parts that need several changes their own child initiatives.

The server is the first work in this repository tracked with Azimuth. The core's own adoption does not block it. This initiative, its changes and the model describe the server. `docs/design.md` is background and is not updated for it.

The repository has one model for the whole of Azimuth. The server's Requirements are the first in it, and the core's come piece by piece, as changes touch it. A capability says what Azimuth does, whichever program does it.

## First model

The first change gives this repository an Azimuth model in the form of alpha.14. Every file belongs to one area, `toolkit`, and there are no Requirements and no components yet. `toolkit` lists its folders and root files one by one, so a later area only adds its own folder or takes one out of that list. Each part of the server adds its own area and component with its first code. CI runs `azimuth lint` on every pull request.

The server is built with the CLI and the libraries of the same worktree. A change may change the core too. Each core behavior that it changes gets its Requirement, Scenarios and Checks in the same change, and from then on the model wins over `docs/design.md` for it. The rest of the core stays under its present rules, and its plain tests keep running in CI.

The first change updates `AGENTS.md` to say the same.

## Users and operation

Azimuth Server is open source and is released as versioned Docker images. Any team can run an image itself. `app.azimuth.sh` is the managed server. It runs the same released images, and the maintainer keeps it running.

The server's code is licensed under AGPL-3.0, and contributors to it sign a contributor licence agreement (CLA). The rest of the repository stays under Apache-2.0. A lawyer confirms this before the first release of the server.

`app.azimuth.sh` is used in three stages.

1. The maintainer uses it to develop their own projects. One organization is enough.
2. Each student of a course creates an organization on `app.azimuth.sh` and uses it while studying.
3. Later, teams pay to use `app.azimuth.sh` as a service.

No stage waits for anything that only a later stage needs. Records belong to an organization from the first version, so a later stage moves no data.

## Specification, protocol and server

The Azimuth Specification does not depend on the server. What crosses a boundary is specified, and what the server does inside is not.

| Layer | Holds | Where |
| --- | --- | --- |
| Record model and formats | kinds, such as result, review and approval, the shared fields, the JSON form, and a record's id as its digest | new sections of the Azimuth Specification |
| Exchange protocol | sending and fetching records and model content, credentials, versions, errors | a separate document, "The Azimuth Protocol" |
| Product behavior | pages, merge gate, rights, grants, job handling, billing | the server's own Requirements |

The server is the reference implementation of the protocol. If the text and the server disagree, the text wins. A conformance test suite runs against any server. It starts with `records` and grows with each optional part.

The protocol has one required part, sending and fetching records and model content, and optional parts. A server says which parts it supports.

The Specification says "record store" and never "server". A local record store belongs to one machine. A shared record store serves many machines and knows which credential sent each record. Azimuth Server is one implementation of a shared record store.

The protocol is written with the first change of the capability `records`. The record formats and the protocol stay at the level Development until a real project has used them.

## Capabilities

| Capability | What somebody gets | Needs |
| --- | --- | --- |
| `pages` | what every page keeps: languages, addresses, times, the footer, the start page | |
| `access` | sign-in, organizations, projects, rights, tokens for CI and for people's machines | |
| `records` | sending and fetching records and model content through the Azimuth Protocol | `access` |
| `evidence` | status and pages for each Requirement, mechanism and Check | `records` |
| `changes` | the change page, approvals, acceptance, rulings on the issues that reviews raise, the baseline at adoption | `evidence` |
| `merge-gate` | a commit status that holds the merge | `changes` |
| `deployments` | builds, releases, what runs now, and which results apply to it | `evidence` |
| `deployment-gate` | a verdict before a release goes out | `changes`, `deployments` |
| `failure-reports` | a failure opens an issue in the team's tracker | `evidence` |
| `work-log` | cost and time of agent work | `records` |
| `autonomy` | grants, runners, tasks to take | `merge-gate`, `deployments`, `work-log` |
| `statistics` | whether narrowing skips a Check it should run, what it saves, and which Checks are unstable | `evidence` |
| `hosting` | self-service organizations, limits, later billing | `access` |

The first stage builds `access`, `records`, `evidence`, `changes`, `merge-gate` and `statistics` in that order, then `deployments`. The second stage adds `hosting` without billing. The rest has no stage yet. This order is a preference. The map's column "After" says what must wait.

`statistics` comes after `merge-gate` in the first stage. From the first version of `records`, every CI run records which Checks it ran, which it kept, and why. On a schedule CI runs every Check, and a kept pass that now fails on the same inputs is shown as a finding. Statistics never change a status, but a contradicted result stops counting.

## Components

Azimuth Server has three components and a PostgreSQL database.

- **Website:** Next.js, public. Its server side is the backend for the browser (BFF): the browser never calls the API, and only the website's server side does. It serves every page, public pages included. It keeps the person's session token in a cookie that scripts cannot read, and sends it with each call. It has no access to the database.
- **Gateway:** Rust with axum, public. It serves the Azimuth Protocol and the webhooks of the git host, and nothing else. It limits the size and rate of requests and passes them to the API. It has no access to the database.
- **API:** Rust with axum, private. It is never exposed to the internet, and only it has access to the database.

The API checks who the caller is for every request: the person's sign-in from the website, or the machine's token from the gateway. It takes neither component's word for it. From the gateway it accepts only calls of the protocol and webhooks.

Every call from Azimuth's own tools is part of the protocol. The website has one image. The gateway and the API share another. Both images are released together under one version.

Azimuth works with any git host. Only `merge-gate` talks to one, because only the git host can hold a merge. No other capability may need it.

`access` builds the website and the API, with the capability `pages`. `records` builds the gateway for the protocol, and `merge-gate` adds webhooks if it needs them.

## Access and rights

The API checks a named right for every action, such as "approve Scenarios", "accept a change" or "manage members". The check stands in one place, and an action with no named right is refused.

A person gets rights through a role in an organization. The first two stages have one role, the owner, who holds every right. Further roles are new sets of the same rights, and come when a team needs them.

A machine gets a token for one project, which can only send and fetch records and model content and ask for status. No token can make a person's decision, such as an approval.

A decision stays valid when the person who made it later loses the right.

Three mechanisms keep the promises that every capability relies on. `rights-check`: no action runs without a check of its named right. `organization-separation`: no request reads or changes the data of another organization. `credentials`: a session token or a machine's token is stored only as a hash, and stops working as soon as it is revoked.

The refusal of one action is a Scenario of the capability that owns the action. That every route names its right is a structure rule.

## Trust in records

All records have one form, and each kind says who may state it. A person's decision is written by the shared record store itself, after a signed-in person confirmed that exact content. Any tool may show the content and prepare the decision. A credential that an agent or another program can use is never enough to confirm it. How a person confirms is up to the store: in Azimuth Server, it is a page of the website.

Preparing a decision is an optional part of the protocol: the tool sends what should be decided and gets back an address where the person confirms it. It is built with `changes`.

For every record it accepts, the store keeps a receipt: which credential sent it, and when. Trust comes from the receipt and never from the actor that the record names. A record sent with no CI credential is kept and shown as self-reported.

Records are added and never changed or removed by a request. A store does not believe the receipts of another store: records brought from there are shown as history and count for nothing until stated again.

## Failure and recovery

The server is never needed to produce evidence. When it is down, work with the CLI goes on, and a developer's machine keeps its records and sends them later.

CI reuses a result only from the shared record store, which here is the server, and only when CI's credential sent it. When CI cannot reach it, CI runs every Check and says so. Its results are not kept, and the Checks run again when the server is back.

Merges wait. In a long outage the team turns off only the server's status on the git host. The CI job stays a required status of its own, so the merge still waits for the Checks. A person with admin rights can also merge at once. The server later shows both as "merged without acceptance".

The database is backed up continuously to storage outside the cluster. After a loss, at most the last few minutes of decisions are gone, and the person makes them again. Restoring from a backup is tried before the first real use and then on a schedule.

In each sync the CLI learns which of its records the server lacks, and sends them again. An approval is never restored this way, because a machine cannot state a person's decision.

## Languages and regions

The website works in Russian and English from the first version, and both are complete in every release. A person's choice is remembered. Until they choose, the browser's language decides, and English is used when it is neither. Each language has its own addresses, so search engines find both.

What a team writes, such as a Scenario, is shown as written and never translated. The names Requirement, Scenario and Check stay in English in both languages, as in the model files. The protocol carries codes and not sentences, and the website turns them into words.

Times are stored in UTC and shown in the person's own time zone. Dates and numbers follow the chosen language.

## Personal data

A record names a person only by a random id. The name, the email and the sign-in account of a person stand in one place, apart from the records, and nowhere else in the database. The server asks for no other personal data. The mechanism `personal-data` keeps this, and erasing a person uses it later.

When a person is erased, that entry is removed. Their records stay valid and show "deleted person". A list of erased ids, kept apart from the database backups, is applied again after any restore, and backups expire after a fixed time.

`access` builds the one place for personal data. `hosting` builds erasing a person and the list of erased ids, before students arrive.

`app.azimuth.sh` runs in Hetzner, and its backups are kept in Azure. Where the personal data of students may be stored is settled with a lawyer before the second stage.

## Delivery

In the first stage `app.azimuth.sh` runs in a cluster shared with other software, in its own namespace with its own database and credentials. The database has two users, one for the API and one for changes to the tables. It moves to a cluster of its own before the second stage. The move restores a backup there, and the address stays the same. The move belongs to `hosting`.

The infrastructure code and the Argo CD configuration of `app.azimuth.sh` stand in two private repositories of their own.

A release is a version of both images, and `app.azimuth.sh` runs only released versions. The server goes live right after `access`, so every later capability is used for real. A database change works with the version before it, so a release can be taken back without restoring a backup. `server-delivery` adds the Check that holds every later change to this.

The server's status is required for merges only after it has run beside the normal merges of a real project and agreed with them.
