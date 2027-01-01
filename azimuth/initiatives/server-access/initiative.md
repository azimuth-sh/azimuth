# Azimuth Server access

## Request

Give Azimuth Server its first working version: a person signs in on the website, has an organization, creates projects in it, and creates and revokes the tokens that machines use for a project. Every action is checked against a named right, and no organization sees the data of another.

This builds the website and the API with their database, and the one place for personal data. The website works in Russian and English.

It has only what the first stage needs: one organization and the role owner. Organizations that anyone can create, erasing a person, the gateway, records and the installation at `app.azimuth.sh` are built by other initiatives.

## Capabilities

| Capability | What it is about | Built by |
| --- | --- | --- |
| `pages` | the start page, languages and addresses, times, the footer | `server-starts` |
| `access/sign-in` | signing in and out, how long a session lasts, one's own sessions | `first-owner-signs-in`, `own-sessions` |
| `access/organizations` | the owner link, owners, the title and the short name | `first-owner-signs-in`, `projects`, `organization-owners` |
| `access/projects` | creating and seeing projects, and their titles | `projects` |
| `access/tokens` | creating, seeing and revoking tokens | `project-tokens` |

| Mechanism | What it keeps | Starts with |
| --- | --- | --- |
| `personal-data` | names and emails stand in one table and never in logs | `server-starts` |
| `credentials` | sessions, tokens and owner links are kept only as hashes, and no other site can use a person's session | `first-owner-signs-in` |
| `rights-check` | no action runs without its named right | `first-owner-signs-in` |
| `organization-separation` | no request reaches another organization's data | `first-owner-signs-in` |

## Sign-in

A person signs in through an outside sign-in service that speaks OpenID Connect. Whoever runs the server configures one or more of them, and the server has no passwords of its own. `app.azimuth.sh` starts with Google.

The server knows a person by the service and the id that the service gives them, never by email. The name and the email are updated at each sign-in. Two services are two accounts, also when the email is the same.

The API checks the service's answer itself and creates the session. A sign-in can be finished only in the browser that started it. When the service is down, nobody can sign in, but open sessions go on. After the sign-in the server keeps nothing from the service except the id, the name and the email.

## The first owner

A new server has no organization. Whoever runs it starts a command in the API's image, which prints a link. The link works once and for one hour, and the server stores only its hash. The person who opens it signs in, names the organization and becomes its owner. The page shows which account will become the owner, and the link is used up only when the person confirms.

The same command can give an existing organization one more owner. This is the way back when an owner has lost their account at the sign-in service. The command can also remove an owner, even the last one, and prints a link for a new one. Each use of the command is recorded, and the owners of the organization see it on their page.

`first-owner-signs-in` builds the link for a new organization, and the command can be used for several. `organization-owners` builds adding and removing an owner of an existing one.

A person who signs in without such a link and belongs to no organization is told so. The server creates no account and stores nothing about them.

## People in an organization

An organization has one or more owners, and a person may belong to several organizations. In this version only the command of "The first owner" adds an owner, and only it can leave an organization without one for a while.

An owner can remove another owner, or leave. The last owner can do neither. A removed person loses access at once, in open sessions too, and their tokens for the organization's projects are revoked for good, also if they are added again later. Their decisions stay valid. A person with no organization left can still sign in, and sees none.

## Projects

A project on the server is one project of the Azimuth Specification: one model, and every repository that belongs to it. It belongs to one organization.

An organization and a project each have a title and a short name. The title is free text and can change. The short name is in lowercase Latin letters, digits and hyphens, and it stands in the address, as in `app.azimuth.sh/acme/payouts`. A short name of an organization is unique on the server, and one of a project is unique in its organization. In this version a short name cannot change, because repositories and links name it. Words that our pages need cannot be short names.

An owner creates a project on a page, by its title and short name, and can change the titles of the project and of the organization. `projects` builds both. The server asks for no git host and no repository address.

## Tokens

A token is for one project, and its kind is a fixed set of the named rights: to send and fetch records and model content and to ask for status. There are two kinds. A CI token belongs to the project. A personal token belongs to a person, can never do more than that person may, and stops working when they lose access to the project. The server knows the kind of every token. The right to make a person's decision can never be given to a token.

An owner creates both kinds on a page, and a personal token only for themselves. The token is shown once, and the server stores only its hash. The page lists each token with its kind, its name, who created it and when it was last used. An owner can revoke any of them, and it stops working at once. A token that nobody used for 90 days stops by itself. For one never used, the days count from its creation.

When an owner is removed, the page marks the CI tokens that they created, because they may have kept a copy.

`project-tokens` also builds and tests the API's check of a token. The capability `records` adds the gateway in front of it.

## Sessions

A session ends after 7 days without use, and after 30 days in any case. Signing out ends it on the server at once. The server stores only its hash.

A person sees their open sessions on a page, each with its browser and when it was last used, and can end any one or all of them. The server keeps no network address of a person.

A person whose account at the sign-in service was stolen is removed from the organization by another owner, or through the command of "The first owner" when there is none. Removing them ends their access at once.

`first-owner-signs-in` builds signing out and the time limits, and `own-sessions` builds the page.

## Building blocks

The API reads and writes PostgreSQL through `sqlx`, with SQL that the build checks against the real tables. It signs in to the database as a user who can only read and write rows. Changes to the tables run as another user.

The API's code produces its own OpenAPI description, and the website's types for its calls are generated from it. CI fails when either is out of date. This description is for our website only. It is no public interface and can change in any release.

The website and the API each have an area and a component of their own. Their code is licensed under AGPL-3.0, and contributors to it sign a CLA.

## Rights

The API checks a named right for every action, in one place, and refuses an action that names none. That every route names its right is a structure rule. The role owner holds every right in its organization. A few actions belong to no organization, such as signing in and out, one's own sessions, the list of one's organizations and using an owner link. Their rights cover only the person's own account.

Before the organization is known, the API can ask the database only a few fixed questions, such as whose token this is or which organizations a person owns. They are functions in the database, and each answers only its one question.

This is the mechanism `rights-check`. The mechanism `credentials` keeps sessions, tokens and owner links only as hashes, and each stops working as soon as it is ended.

## Separating organizations

Every table with data of an organization names the organization in each row. PostgreSQL itself shows and changes only the rows of the organization that the current request is for, and with none set it shows nothing. The API's code checks the rights as well, so a mistake in one of the two is caught by the other.

Only the rights check says which organization a request is for, after it found that the caller belongs to it. No other code can set the organization or reach the data without that answer, apart from the fixed questions in "Rights". A Check calls every route as a member of another organization and expects to be refused.

The API's database user cannot turn this off.

The tables of people, sessions and owner links belong to no organization. They stand in a short list, and a Check fails for any other table without this protection.

A project or an organization that the caller may not see gets the same answer as one that does not exist.

This is the mechanism `organization-separation`. Its Requirement says what is promised, and PostgreSQL's protection and the single place that sets the organization are its realization.

## Website and API

The website is built with Next.js, and its server side alone calls the API. The browser never does. The session stands in a cookie that scripts cannot read. The API is built with Rust and axum, is not reachable from the internet, and alone reaches the database. It checks the caller itself for every request.

The website and the gateway pass on the session or the token that they received, and the API looks it up. It never believes a header that only names a person. It has one port for the website, which accepts only sessions, and one for the gateway, which accepts only tokens and comes with `records`. What needs no sign-in, such as the start page, works without a session.

One command starts the website, the API and the database on a developer's machine, with a small sign-in service beside them for development and tests. The server has no way to skip signing in. The start page says whether the server works, and nothing more about it.

Every page is complete in Russian and English, and each language has its own addresses, such as `/ru/acme/payouts`. An address with no language leads to the one that the person chose, or else to the browser's language, or else to English. That is why `en` and `ru` cannot be short names of organizations. The API answers with codes, and the website turns them into words. Times are shown in the person's own time zone, and a team's own text is never translated.

The website refuses a request that another site sends in a person's name.

Every page ends with a small footer: "Azimuth is made in Kazakhstan ❤️", in Russian «Azimuth сделан в Казахстане ❤️», the version, and a link to the source code. The name Azimuth is written in Latin letters in both languages.

The website has one image, and the API has another. Both are released under one version. The gateway comes with the capability `records`, in the API's image. Until then tokens can be created and revoked, but no machine can use one.

## Personal data

The name, the email and the sign-in id of a person stand in one table. Everything else, such as an owner, a token or a session, names the person by a random id. The server asks the sign-in service for the name and the email, and for nothing more.

Logs never hold a name, an email, a session, a token or an owner link.
