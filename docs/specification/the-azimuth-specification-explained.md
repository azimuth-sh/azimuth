# The Azimuth Specification Explained

Status: first reading draft, written against the third update of Draft 0.1 of the Azimuth Specification.

This document explains the Azimuth Specification. It binds nobody. It adds no rules of its own. Where this document and the Azimuth Specification differ, the Azimuth Specification wins.

Every rule that is explained here is cited by its number in parentheses, for example "(rule 3.1.2)". Look the rule up in the Azimuth Specification when you need its exact words.

Some rules in the Azimuth Specification are still proposals or fill-ins that the maintainer has not agreed. Where an explanation rests on one, the sentence ends with "(not settled yet)". Read those sentences as the current best picture, not as a promise.

## A note on words

Three things need care.

- "The Azimuth Specification" is the standard itself. We always write it whole (rule 1.2).
- The word "Specification" on its own means only the Azimuth Specification. The intent file of a capability or of a mechanism is `intent.md` (rule 1.3).
- A numbered statement of the standard is a rule (rule 1.4). A "Requirement" is something a team writes.

Three words get a capital in prose: Requirement, Scenario and Check. Each has an id and a status, and evidence is about each of them. Each is also an everyday word, and the capital keeps it apart from its common sense. Every other word is lower case: capability, mechanism, pattern, term, choice, area, component, model, and the two reviews (rule 1.19). (not settled yet)

The structure words of the model files, such as `Requirement`, `Scenario`, `Mechanism`, `Pattern`, `Check` and `Context`, are always written in English. The prose around them can be in any language (rules 12.4.8 and 1.17).

The examples use one invented product, `payouts`. It lets customers move money from their balance to their bank account, the way a seller withdraws earnings from a marketplace. Each such transfer is a payout. The product has an API, a worker, a website, a database, a message broker, a cache and a bank. Examples teach. No rule is ever taken from an example alone (rule 1.18).

---

## 1. Why Azimuth exists

Azimuth is an open specification of intent and evidence, with a toolkit. Its headline is "Evidence that agent-written code meets its intent." Section 3 explains how the Specification, the toolkit and extensions fit together.

Tools keep intent, but not evidence you can trust. An agent writes faster than a person can read, and a test that passed last week still looks green after the code it tested has changed. Trust needs three things. A result counts only for the exact code and text it ran on. Nobody can weaken the evidence without others seeing it. And the tests really show what the intent asks for: Azimuth does what it can to make them do so, and shows where they fall short.

Azimuth gives each of the three a mechanism:

- **Current:** a result counts only for the exact code and text it ran on (rules 10.1.4 and 10.1.5).
- **Not weakened unseen:** removing a Check or its test needs a person's approval (section 13 of the Azimuth Specification, change classes).
- **The tests show the intent:** each test answers a written claim about a Scenario a person approved (rules 2.21 and 7.1.1). A second reader judges whether the tests really show the Requirement (rule 9.3.4). Later, a tool breaks the code on purpose to see whether the Checks notice (Challenges, not covered by this draft).

*Why Azimuth* explains how teams check agent code today, and where Azimuth fits.

### Two questions

A person still has to answer two questions, and Azimuth gives each one a home.

- **What did we ask for?** That is intent. People read and approve it (rule 2.8). An agent may draft it. Only a person accepts it (rule 2.37).
- **How far does the code do it, and how do we know?** That is evidence (rule 2.31). Tools compute it from tests, from structure rules and from reviews.

## 2. The main ideas

### Two kinds of intent

Intent comes in two kinds.

**Product intent** says what users see the system do. It matters to the people the system serves. For example: a payout above the account's limit is refused and moves no money.

**Engineering intent** says what the system does inside, where users don't see it. It matters to the engineers who keep the system running. For example: when a cached item expires, the database gets one query for it, however many readers ask for it at once, so a busy minute cannot overload the database.

### Realization

How the code achieves either kind is not intent. It is realization. The limit holds because the API checks it in the same database transaction that records the payout. The database gets one query because a lock lets one reader load the item while the others wait. The team writes each such choice down, with its reason.

### Evidence

Evidence shows how far the code does what the intent says. Tools make it in three ways, the same for both kinds (rule 9.1.1).

The team writes down how the evidence is made: each Check, what it claims and which tests show it. That is verification, and it lives in `verification.md`. A Check is not evidence yet. Only when tools run it does it give a result, and that result is the evidence.

**A test** runs the system and looks at what happens. One test asks for a payout above the limit and finds it refused and the balance unchanged. Another sends 200 readers for one expired item at once and counts the queries that reach the database: exactly one.

A test can also look at a running system. A probe tries to reach the payouts database from outside the network and finds that it does not answer. Another test sends two payouts at once and finds that they cannot both pass the limit. Section 11 lists more kinds.

**A structure rule** checks how the code is built (rule 2.49). For example, a structure rule finds every place that reads a cached item and reports any that skips the shared reader.

**A review** is a reader's judgment. An agent that did not write the code reads the choices and the code and says whether the code follows them: is the limit really checked in the same transaction that records the payout?

Each result is tied to the exact code and text it came from. When they change, the result stops being current until the test, the structure rule or the review runs again.

### Changing realization

The team can change realization without changing intent. Say they replace the lock with another way to load an item once. This is work for an agent. Nobody approves the intent again (rule 10.2.3), and nobody has to read the new code. Only the evidence is made again: the tests run on the new code and show whether the intent still holds.

### Requirement, Scenario and Check

Intent and evidence are written in three linked pieces.

**A Requirement** (rule 2.11) says one thing the system must do. For example: a payout above the account's limit is refused and moves no money.

**A Scenario** (rule 2.12) is one concrete case of a Requirement: a situation, an action, and what follows. For example: a customer asks for a payout above the limit, and the answer is a refusal with the balance unchanged.

**A Check** (rule 2.21) shows that one Scenario holds. It says what it shows and names the tests that show it. For example: a test asks the API for a payout above the limit and finds the balance unchanged.

Requirements and Scenarios are intent, so people approve them. A Check is verification: it says how to show that a Scenario holds. When tools run it, its result is evidence. These three words are written with a capital letter so you can tell them from everyday words. A Check is a written claim with its tests, while to check something is only to look at it. The same goes for a Requirement and a Scenario.

A Requirement is proven only when every Scenario has a Check that passed (rule 11.1). Without Checks nothing fails: status shows each Scenario as a gap, and the Requirement stays incomplete. A team can also ask for reviews. A realization review judges the code: whether it follows the choices and does what each Scenario says. A verification review judges the Checks: whether together they show the Requirement, and what they miss.

## 3. The standard and its tools

### What Azimuth is made of

Azimuth has three layers.

- **The Azimuth Specification** fixes three things:
  - **The files and every line in them.** For example, `## Requirement: payout-above-the-limit-is-refused` in `intent.md` starts a Requirement (rule 12.4.1), and `Checks: required` in `verification.md` means every Scenario needs a Check (rule 9.4.6).
  - **The kinds of evidence:** tests, structure rules and reviews (rule 9.1.1).
  - **When a result still counts.** For example, a passed Check stays current until the code or text it ran on changes (rule 10.1.5).

  Two programs that follow the Specification read the same files and show the same status (rules 1.12 and 1.13). Anyone may write such a program.
- **The Azimuth toolkit** is one such program: the `azimuth` command and its adapters. It is the reference implementation, and it shows how the Specification works in practice.
- **Extensions** can come from anyone. A team that tests with Go writes an adapter for `go test`, and its Checks work like any other (rule 2.23). A package adds patterns and a structure profile for one framework. An editor plugin reads the same files and shows status next to each Requirement.

The files stay when the tools change. Your intent and its evidence are plain text in your repository (rule 12.1.1), and no single program owns them.

OpenTelemetry has the same shape: one specification for traces and metrics, with libraries and backends from many makers.

### About the Azimuth Specification

The Azimuth Specification defines the files, the words inside them, the kinds of evidence, and one rule that says when evidence still counts.

The Azimuth Specification calls itself a draft. Every section has the stability level Development. That means the maintainer can change any section in any way, with no notice (rules 1.8, 1.9 and 1.11). The Azimuth Specification has a formal form and this narrative form (rule 1.5). The formal form writes its key words in capitals, as internet standards do (rule 1.1). This narrative form does not.

### Following the standard

An implementation is a program that reads or writes Azimuth model files, or computes evidence or status from them (rule 1.12). It says which sections it claims to follow (rule 1.14). It follows a section when it keeps every mandatory rule of that section (rule 1.13). It can offer more than the standard describes, as long as it does not break a section it claims (rule 1.15).

What the standard fixes, and what an implementation chooses:

| The standard fixes | An implementation chooses |
| --- | --- |
| what a Requirement, a Scenario and a Check are, and what each holds | how it stores them inside: a database, a cache, one big file |
| how they are written in a repository: folders, file names, headings and declaration lines | its commands and their names |
| when evidence is current, owed or stale | how it shows status: a terminal, a web page, an editor |
| the status words and what each means | what else it prints, such as a JSON report |

---

## 4. The files of a project

Start with the shape of a project. Everything else stands on it.

### The project, repositories and areas

A project is everything Azimuth treats as one product (rule 2.1). It has one or more repositories (rule 3.1.1). A repository is one git repository (rule 2.2).

One repository is the model repository. A project has exactly one (rule 3.1.2). The model repository holds the project file `azimuth/project.toml`. No other repository holds one (rules 3.1.3 and 12.3.1). Every repository, the model repository too, holds `azimuth/repository.toml`. That file gives the repository's name, the name of the model repository, and where each area of the repository is on disk (rules 3.1.4 and 12.3.2).

Areas say who is responsible for which code. A person lists the folders and files of each area in `repository.toml`. Tools find the classes and methods inside them.

How many repositories a project has, and where their borders run, is a decision about how people organize work. It can change: a repository splits, or two merge. Areas stay. The model names areas, never repositories, so a split only changes which repository lists an area.

Two rules follow. A declaration in the model names an area, never a repository (rule 3.1.11). A record of what happened to a commit keeps the repository and the path (rule 3.1.12). The record keeps them because it says what happened to that one commit, and a commit lives in one repository.

A repository usually holds several areas. The `payouts` repository holds seven, from `payouts-api` to `bank` (rule 3.1.10). Each area belongs to exactly one repository (rules 2.3 and 3.1.5).

Three rules keep areas apart:

- Every file of a repository belongs to exactly one area of that repository (rule 3.1.6).
- Areas of one repository do not overlap. A mount is a folder or a single file (rule 3.1.7).
- An area name is unique in the project (rule 3.1.9). (not settled yet)

An area can also have no files. That happens when the area is a slice inside an external component and the project keeps no files for it (rule 3.1.8).

### Components

A component is something that runs (rule 2.4). Every component names at least one area (rule 3.2.2). Its name is unique in the project (rule 3.2.1). The system is all the components the project declares, external ones included (rule 2.48). (not settled yet)

Nobody in the project builds an external component. A database, a broker, a cache and a bank are external components (rule 2.5). The project declares them like any other component, with areas (rule 3.2.3). One external component can have several areas. Several databases of one database server are several areas of one component (rule 3.2.4). The project file has no flag that says "external" (rule 3.2.5). (not settled yet)

A component can have sides, such as `browser` and `server`. A side is a named part of a component whose code reaches the other parts only over a link (rule 2.6). A component lists its sides with the optional key `sides` (rules 3.2.6 and 12.3.3). A component with no sides never gets a side in a link line (rule 3.2.10). (not settled yet)

### The payouts project

These examples show the written form, which the Azimuth Specification fixes in its section 12. The rules about evidence and status speak about the model, whatever form it takes (rules 12.1.1 and 12.1.5).

This is the project file of `payouts`. It declares areas and components. Only `website` has sides.

```toml
# azimuth/project.toml

[[repository]]
name = "payouts"
target = "main"

[[area]]
name = "payouts-api"
repository = "payouts"

[[area]]
name = "website"
repository = "payouts"

[[area]]
name = "payouts-db"
repository = "payouts"

[[area]]
name = "payouts-cache"
repository = "payouts"

[[area]]
name = "bank"
repository = "payouts"

[[component]]
name = "payouts-api"
areas = ["payouts-api"]

[[component]]
name = "website"
areas = ["website"]
sides = ["browser", "server"]

[[component]]
name = "postgres"
areas = ["payouts-db"]

[[component]]
name = "redis"
areas = ["payouts-cache"]

[[component]]
name = "bank"
areas = ["bank"]
```

The full example in the Azimuth Specification also declares the worker and the broker the same way. This excerpt keeps the first few.

Look at the names. The database is the component `postgres`, and its area is `payouts-db`. The cache is the component `redis`, and its area is `payouts-cache`. A component says what runs. An area says which slice of the project holds the component's files. For an external component, those are the files the project keeps for it, such as its settings and how it is deployed. For example, `deploy/redis/redis.conf` tells Redis to drop the least recently used keys when its memory is full.

The repository file says where each area is on disk.

```toml
# azimuth/repository.toml

name = "payouts"
model_repository = "payouts"

[[area]]
name = "payouts-api"
mounts = ["payouts-api", "azimuth"]

[[area]]
name = "website"
mounts = ["website"]

[[area]]
name = "payouts-db"
mounts = ["deploy/postgres"]

[[area]]
name = "payouts-cache"
mounts = ["deploy/redis"]

[[area]]
name = "bank"
mounts = []
```

`postgres`, `redis` and `bank` are the external components of `payouts`. Their areas are `payouts-db`, `payouts-cache` and `bank`. The bank has an area with no files, because the project builds none of it.

### The model: capabilities, mechanisms and patterns

The intent of a project lives in the model. The model is every capability, mechanism and pattern of the project (rule 2.47). They stand in three sibling folders (rules 3.3.8 and 12.2.6).

```text
azimuth/
  capabilities/   what users see the system do
  mechanisms/     what the system does inside, where users don't see it
  patterns/       a definition of intent that many Requirements reuse
```

The next paragraphs take the three in turn.

Capabilities say what users see the system do. Here "users" means anybody outside the system who meets it, such as customers, operators or another system. A capability is a folder under `azimuth/capabilities/`, at any depth (rules 2.7, 3.3.1 and 12.2.1). It holds Requirements about what users see, and the files that back them up.

The capability folders follow what the system does. They do not have to follow the areas (rule 3.3.2). A capability called "payout summaries" can touch the API, the website and the cache at once.

A capability folder can hold four kinds of file. All are optional. It can also hold child capabilities (rules 3.3.3 and 12.2.2).

Mechanisms say what the system does inside, where users don't see it. A mechanism is a folder `azimuth/mechanisms/<name>/` (rules 3.3.4 and 12.2.3). It holds `intent.md`. It can also hold `realization.md` and `verification.md`, as a capability does (rules 3.3.5 and 12.2.4). (not settled yet)

A pattern is a folder `azimuth/patterns/<name>/` (rules 3.3.6 and 12.2.5).

So a capability and a mechanism have the same three files and the same shape (rule 5.1.3). The folder tells them apart, not the file name (rules 3.3.7 and 12.2.8).

| File | Holds | Guarded by |
| --- | --- | --- |
| `intent.md` | Requirements: product intent in a capability, engineering intent in a mechanism | the approval of a person |
| `realization.md` | links, resources, mechanism lines, code lines, choices | the realization review |
| `verification.md` | Checks | the verification review, when one is declared |
| `README.md` | an explanation | a staleness mark |

This table is rule 12.2.8. "Guarded" means that after a change to the file, nobody trusts it again until its guard has looked at it. The guard of a mechanism's `intent.md` is a fill-in. (not settled yet)

### Ids

Ids name the things in the model. The rules are short and strict.

- A person writes an id by hand, in lowercase Latin letters, digits and hyphens (rule 3.4.1).
- Nobody derives an id from a title. A title is content and can change while the thing stays the same (rule 3.4.2).
- A Requirement id is unique in the whole project, capabilities and mechanisms together. It does not contain the path of its capability or mechanism (rule 3.4.3). (not settled yet)
- A Check id is unique in the whole project, whether its Scenario stands in a capability or in a mechanism (rule 3.4.4). (not settled yet)
- A Scenario id is unique inside its Requirement. The pair of the Requirement id and the Scenario id identifies the Scenario (rule 3.4.5).
- A mechanism name is unique in the project (rule 3.4.6). (not settled yet)
- A pattern has a name, unique in the project, and no id (rule 3.4.8).
- A component and an area can share a name. The place of the name in the line tells which one it is: after `in` it is an area, before or after `to` in a link line it is a component, after `Mechanism:` it is a mechanism (rule 3.4.9). (not settled yet)

Why write ids by hand? The id is the identity. If an id came from a title, renaming the title would cut the evidence loose from its Requirement.

### How a model file is written

A model file is Markdown. A structure heading has a structure word, a colon and an id, as in `## Requirement: payout-summary-is-fresh` (rule 12.4.1). The reader looks at the word and ignores the heading level (rule 12.4.2).

The text under a heading is free prose in any language. It has no fixed shape such as Given, When, Then (rule 12.4.3).

A line that starts with a declaration word and a colon is a declaration, wherever it stands under its heading (rule 12.4.4). The declaration words are `Context`, `Checks`, `Realization review`, `Verification review`, `Focus`, `Reuse`, `Suite`, `Pattern`, `Fill`, `Term`, `Link`, `Resource`, `Mechanism`, `File`, `Folder`, `Unit` and `Kind` (rule 12.4.5). A Check is not a declaration word. It is a structure word of its own, written as a list item `- Check: <id>` (rules 12.4.8 and 12.4.5). A line that starts with any other word and a colon is plain prose (rule 12.4.6).

`realization.md` and `verification.md` repeat the heading of the Requirement they talk about, and add their own part (rule 12.4.7). So one Requirement has text in three files, and nobody copies an id.

---

## 5. Product intent

A Requirement says what has to hold (rule 2.11). The folder it stands in tells you who it is for. A Requirement in a capability says what users see the system do (rule 5.1.6). (not settled yet) We call that product intent (rule 2.9). It lives in the `intent.md` of a capability (rules 4.4.1 and 12.5.1).

### Requirement and Scenario

A Requirement states what has to hold (rule 4.1.1). A Scenario is one concrete case of it (rule 4.1.5). The Scenario heading stands under the heading of its Requirement (rules 4.1.6 and 12.5.5).

Here is the first Requirement of `payouts`.

```markdown
## Requirement: payout-above-the-limit-is-refused
A payout above the account's limit is refused and moves no money.

### Scenario: refusal-moves-no-money
A customer asks for a payout above the account's limit.
The answer is 422 and the account balance is unchanged.
```

The Requirement says what has to hold. The Scenario shows one case.

Two rules shape a Requirement of a capability.

- The Requirement and its Scenarios describe the system as users meet it (rule 4.1.2).
- A Requirement is not cut by component (rule 4.1.3). A customer does not care which of your services refuses the payout.

One exception exists. A Requirement can name a component boundary when users meet the system at that boundary (rule 4.1.4). A public API is such a boundary.

Users are not only customers. Operators, marketing and sales are also roles of product intent (rules 2.9 and 5.1.8). (not settled yet)

One Scenario can be shown in more than one way. A Requirement can have several Checks at several doors for one Scenario (rule 4.1.7). A door is a place where somebody outside enters the system: a route, a page, a message, the start of a component (rule 2.20). (not settled yet)

### The value rule

Does the number go into the Requirement? The Azimuth Specification gives a clear test.

- A value goes into intent only when users depend on it (rule 4.2.1).
- A value the team can change without breaking anybody stays in configuration. The Requirement names it without the number (rule 4.2.2).
- When a value does go into intent, a Check shows that it holds (rule 4.2.3).

So "a payout above the limit is refused" is a good Requirement. "The limit is 5,000" belongs in configuration, unless a customer contract fixes 5,000.

### Context

A Requirement or a Scenario can carry `Context:` lines. Each line gives one key and one exact value, as `Context: <key>=<value>` (rules 4.3.1 and 12.5.3). A Scenario takes the conditions of its Requirement and can add its own (rule 4.3.2). If a Scenario gives an inherited key another value, lint reports it (rule 4.3.3). A Check adds no condition of its own (rule 4.3.4).

Context is how a Requirement says "this holds only here". Say the condition is false in a deployment. Then the Requirement or Scenario reads "Not applicable here", and no evidence is owed for it there (rule 11.12). The Azimuth Specification does not yet say where a deployment gets its keys and values (see the last section).

### Reviews and Checks are not asked for here

`intent.md` does not ask for reviews. A team asks for Checks and reviews in `verification.md` (section 8 shows how) (rules 9.4.1 and 12.6.6). A Requirement that asks for no review has no review owed, and its status reads "not reviewed" (rule 4.4.3).

A Requirement that requires a realization review has an entry in the `realization.md` of its capability or mechanism (rule 4.4.4).

Two more rules keep the files apart.

- A person's approval guards `intent.md` (rule 4.4.5).
- A Requirement holds no Check. Checks go in `verification.md` (rule 4.4.6).

---

## 6. Engineering intent

Product intent covers what users see. Code also keeps things true inside the system, where users don't see them. The shared cache of `payouts` is one case. It keeps the API instances from flooding the database. No customer asks for that. The system needs it.

A mechanism holds Requirements about what the system does inside, where users don't see it. Its code or configuration can live anywhere in the project (rule 2.13). (not settled yet)

### One shape, two places

Hold on to this point. A capability and a mechanism have one shape. They differ only in who the Requirements are for (rules 5.1.2 and 5.1.3).

Product intent and engineering intent are names for where a Requirement stands. They are not two kinds of element (rule 5.1.2). A Requirement in a capability is product intent. A Requirement in a mechanism is engineering intent (rule 5.1.1).

| | Product intent | Engineering intent |
| --- | --- | --- |
| What it holds | Requirement | Requirement |
| Folder | `azimuth/capabilities/<capability>/` | `azimuth/mechanisms/<name>/` |
| Intent file | `intent.md` | `intent.md` |
| What it says | what users see the system do | what the system does inside, where users don't see it |
| Backed up by | `realization.md`, `verification.md` | `realization.md`, `verification.md` |

A Requirement in a capability says what users see the system do (rule 5.1.6). (not settled yet) A Requirement in a mechanism says what the system does inside, where users don't see it (rule 5.1.7). The folder tells you which one you are reading (rule 5.2.1). (not settled yet)

What do you gain from the same shape? Everything that works for a Requirement works in both places. The `Context:` lines, `Pattern:` and `Fill:`, the requests for Checks and reviews, status, ids and lint all work for a mechanism's Requirements, with no extra rule (rule 5.1.10). Checks under its Scenarios prove every Requirement, in a capability and in a mechanism alike (rule 5.1.4). A Requirement of a mechanism declares the same two reviews as any other Requirement (rule 9.3.6).

A Requirement of a mechanism, and its Scenarios, can name any component, area or resource of the system (rule 5.1.9). (not settled yet) A capability's Requirement keeps to what users meet (rule 4.1.2). That is the difference in wording.

How a thing is built is a different matter. The lock inside a cache is how, not what. So it goes in `realization.md`, on both sides, in a capability and in a mechanism (rule 6.7.1).

### The mechanism file

A mechanism is a folder `azimuth/mechanisms/<name>/` with `intent.md` (rules 12.2.3 and 12.2.4). The file starts with a heading `# Mechanism: <name>`. Under it come `## Requirement:` items, each with `### Scenario:` items, just as in a capability (rules 5.2.2 and 12.5.4). The prose under the heading says what the mechanism is for (rule 5.2.3). Each thing the mechanism keeps true is a Requirement (rule 5.2.4).

```markdown
# Mechanism: shared-cache
Reads of payouts data go through one cache that never floods postgres and never keeps a value older than the last commit.

## Requirement: one-load-per-key
When a key expires, each instance of payouts-api sends at most one query for it to postgres, however many readers ask at once.

### Scenario: expired-key-in-one-instance
A key expires. 200 readers ask for it at once in one instance of payouts-api.
postgres receives one query for the key.
```

The heading names the mechanism. The Requirement says what the cache keeps true for the API instances. The Scenario is one case.

### When to make a mechanism

Make a mechanism only when what it keeps true deserves its own evidence (rule 5.2.6). Do not make one per service just to prove wiring. The realization review guards the wiring and, where wanted, an enforced rule does (rule 5.2.10).

Many Requirements and other mechanisms can use one mechanism. To use one, write a `Mechanism:` line in the `realization.md` of the user, with a choice where needed (rule 5.2.7).

A mechanism names the units, resources and settings of one project. Nobody writes it to be reused unchanged in another project (rule 5.2.8). (not settled yet) The thing to reuse is the pattern, which comes later. A person's approval guards the `intent.md` of a mechanism (rule 5.2.9). (not settled yet)

Units of code or configuration keep a mechanism, wherever they live. That includes infrastructure code and housekeeping scripts (rule 5.2.11). (not settled yet)

### Metrics

A mechanism can name the metric it produces with a `Resource:` line in its `realization.md`. It writes the metric as a Requirement when an alert depends on the exact meaning of the metric (rule 5.2.12). The Azimuth Specification says no more about metrics.

---

## 7. Realization

Intent says what. Realization says how, in this project. A `realization.md` serves a capability and a mechanism alike. It holds the current choices of how, and the names that connect intent to components and code (section 6 of the Azimuth Specification).

### Entries

An entry is the part of a `realization.md` that belongs to one Requirement (rule 2.15).

- The `realization.md` of a capability holds one entry for each Requirement that needs one, under a copy of the Requirement heading (rule 6.1.1).
- The `realization.md` of a mechanism starts with `# Mechanism: <name>`. A shared part follows. After it can come an entry per Requirement, naming only what that Requirement and its Scenarios mention (rule 6.1.2). (not settled yet)
- An entry holds `Link:`, `Resource:` and `Mechanism:` lines and choices with their reasons, and nothing else (rule 6.1.3).
- An entry of a Requirement never holds code lines (rule 6.1.3).
- The shared part of a mechanism holds `File:`, `Folder:`, `Unit:` and `Kind:` lines. It also holds `Mechanism:` lines and choices (rule 6.1.4). (not settled yet)

So a Requirement's entry names links, resources and mechanisms, and explains its choices. The mechanism that keeps the code names the code, once, in its shared part.

### Links

A link is a named way two components talk, such as a route or a message (rule 2.16). A link line has a fixed form.

```text
Link: <kind> <address>, <from> to <to>
```

That is rule 12.8.3, which writes down what a link holds (rule 6.2.1). (not settled yet) `<from>` and `<to>` each name a component, and a side can follow in parentheses. Links always end at components (rule 6.2.2). An outside party can also be one end of a link (rule 6.2.6).

Azimuth knows four kinds of link: route, path, setting key and message. A table is a kind of resource, not a kind of link (rule 6.2.4). (not settled yet) A structure profile can add more link kinds (rule 6.2.5).

A link line looks the same whether or not a structure profile reads the area (rule 6.2.3). What changes is who checks it.

| Situation | Who checks the link line |
| --- | --- |
| A structure profile reads the area | lint, against the graph the profile builds (rule 6.2.7) |
| No structure profile reads the area | the realization review (rule 6.2.8) |

The profile knows how its stack writes links in code. The core only knows how a link line is written and what the link kinds are. If a profile cannot match a link, lint reports it or the reviewer judges it (rule 6.2.10).

A Requirement or a mechanism can name no links at all. That is a normal state (rule 6.2.9).

### Resources

A resource is a named thing that exists apart from the code that uses it. A table, a queue, a keyspace and a content folder are resources (rule 2.17). A piece of code is never a resource (rule 6.3.2). Resources are not only infrastructure. A flag and a cluster object are resources too (rule 6.3.3).

A resource line looks like `Resource: <kind> <name>, in <area>`, as in `Resource: table payouts, in payouts-db` (rule 6.3.4). (not settled yet) Every resource line names its area (rule 6.3.5). It can also name a path inside its area, and it does so only when the path is part of the resource's identity (rule 6.3.6). A Requirement that is measured over time can name its goal as a resource (rule 6.3.7).

Name a resource only when what has to hold depends on who else touches it. Once you name one, the realization review goes stale when a unit starts to use that resource. No Check becomes owed because of that (rule 6.3.8). A manifest is a unit. A cluster object is a resource only when something depends on its name (rule 6.3.9).

### Mechanism lines

A `Mechanism: <name>` line in an entry says "this uses that mechanism". The name has to be a mechanism of the project (rules 6.4.1 and 12.8.5). The line can stand in the entry of a Requirement and in the `realization.md` of a mechanism. Lines one after another make a chain (rule 6.4.2). The `Mechanism:` lines of a project never form a cycle (rule 6.4.4). Where a structure profile exists, lint checks each line against the graph (rule 6.4.5).

One rule matters a lot later. A `Mechanism:` line does not change the status of the Requirement that holds it (rule 6.4.3). Using a mechanism does not lend you its proof.

### Code lines

The shared part of a mechanism's `realization.md` names its code with four kinds of line. Read each one as a boundary (rule 6.5.1).

| Line | Names |
| --- | --- |
| `File:` | one path in an area |
| `Folder:` | a path prefix in an area |
| `Unit:` | one unit that a structure profile finds, of any size |
| `Kind:` | every unit of one kind in an area |

A `File:` or `Folder:` line names its area, as in `File: src/Caching/CachedReader.cs, in payouts-api`. The path counts from the mount of that area, not from the root of the repository. So if someone moves the folder, only `repository.toml` changes. If a path is found under two mounts of one area, lint reports it. A `Kind:` line looks like `Kind: <kind>, in <area>` (rules 6.5.2 and 12.8.6). (not settled yet) A mechanism names each unit that keeps one of its Requirements true, configuration files of external components included (rule 6.5.3). (not settled yet)

With no structure profile, `File:` and `Folder:` do the work. A project that adopts a profile can swap them for `Unit:` lines. It does not have to (rule 6.5.4). A structure rule about size, such as one type per file, belongs to each structure profile, kind by kind. The core states no such rule (rule 6.5.5). Digests stay at the size of a file (rule 6.5.6).

Where a profile reads the area, each code line is expected to match the profile's units. The graph and the lint of `Mechanism:` lines use them (rule 6.5.7). (not settled yet)

### Choices

A choice says how the team built something, with the reason for it, written in prose (rule 2.19). A choice can change without anyone approving the intent again. A decision note in an initiative is a different thing: a dated record of what people decided. It starts with the marker `- Choice:`. The paragraph under the marker gives the reason (rules 12.8.7, 6.6.1 and 6.6.2). (not settled yet) A choice has no type, no name and no id (rule 6.6.3). (not settled yet)

A choice says why. It never says only what (rule 6.6.4). It earns its place only if a capable agent, reading the intent and the code, would get it wrong or undo it (rule 6.6.5). A choice never carries a Check. If a choice needs a test, rewrite it as a Requirement of a mechanism (rule 6.6.6). The realization review judges choices (rule 6.6.7).

### What realization.md is

`realization.md` is the current set of choices, links, resources, `Mechanism:` lines and code lines (rule 6.7.1). It is not a diary. The history of a choice lives in archived plans, decision notes and git (rule 6.7.2).

Some things never go into it.

- Domain entities, API contracts and database schemas. They belong to the plan of a change (rule 6.7.3).
- A tour of the code, or behavior that a Scenario already says (rule 6.7.4).

Write it alongside the code, once the code works (rule 6.7.5).

Azimuth has no design element and no `Design:` line. What a design promises becomes a pattern, and a Requirement of a mechanism uses it. What a design chooses is material that a package hands to an agent at adoption. The agent writes it into the mechanism's `realization.md`, in the project's own names (rule 6.7.6).

### Realization in the payouts example

Here is the entry for the Requirement `payout-summary-is-fresh`. It stays with us for the rest of the story.

```markdown
## Requirement: payout-summary-is-fresh
Link: route GET /payouts/summary, website (server) to payouts-api
Resource: table payouts, in payouts-db
Resource: keyspace payout-summary, in payouts-cache
Mechanism: shared-cache

- Choice: summary keys live in the cache for at most one second.
  An invalidation lost while the cache is down can then never outlive the freshness bound.
```

The entry names one route link, from the website's server side to the API. It names two resources, a table and a keyspace. It says the Requirement uses the mechanism `shared-cache`. It records one choice with its reason.

Next, the `realization.md` of the mechanism itself.

```markdown
# Mechanism: shared-cache
File: src/Caching/CachedReader.cs, in payouts-api
File: payouts-cache.conf, in payouts-cache
Mechanism: redis-fallback

- Choice: single-flight is held per process with an in-memory lock, not with a Redis lock.
  A few instances each loading a key once is a bounded cost, cheaper than a lock round trip on every miss.

## Requirement: one-load-per-key
Resource: table payouts, in payouts-db
```

The shared part comes first. It names two files, and one of them configures an external component. It uses another mechanism, `redis-fallback`. A choice explains a trade that an agent could otherwise undo. Then comes the entry for the Requirement `one-load-per-key`. It names only what that Requirement mentions.

---

## 8. Verification

Verification shows that each Scenario holds. It lives in `verification.md`, in Checks, and in the tests the Checks name.

### The Check

A Check is one claim about a Scenario, backed by marked tests (rule 2.21). A Check makes one claim (rule 7.1.1). It stands under a Scenario and nowhere else (rule 7.1.2).

A person declares a Check in `verification.md` as a list item `- Check: <id>` under a Scenario heading. Indented lines follow: `Suite: <name>`, the claim, and optionally `Reuse:` (rule 12.6.1). A Check names exactly one suite, and the project file declares that suite (rules 7.1.4 and 12.3.4). A suite is a declared group of tests that one area holds (rule 2.25). In `verification.md`, the Scenario heading stands under the heading of its Requirement, in a capability and in a mechanism alike (rules 7.1.5 and 12.6.2). Under those headings the file holds only Checks (rules 7.1.6 and 12.6.3).

The claim follows a fixed order. It says through which door the tests look, what each part shows, and what is not shown (rule 7.1.7). The last item matters. A claim that says what it does not show is honest about its limits.

A Check of a mechanism is an ordinary Check (rule 7.1.8).

### Checks of the freshness Requirement

```markdown
## Requirement: payout-summary-is-fresh

### Scenario: change-reaches-readers-within-the-bound
- Check: summary-change-reaches-readers-within-one-second
  Suite: api
  Through GET /payouts/summary, a payout that changes is seen by the next read after one second, and no later read shows the older value.

### Scenario: summary-loads-while-the-cache-is-down
- Check: summary-loads-with-the-cache-down
  Suite: api
  Through GET /payouts/summary, with the cache stopped, the summary shows current figures within two seconds. Not shown: the browser.
```

Both claims start with their door: `GET /payouts/summary`. The second claim also says what it does not show: the browser.

### Tests and markers

A test is anything an adapter can list, run and report on (rule 2.23). A marker is the text on a test that enrolls it in a Check (rule 2.24). A marker enrolls a test in exactly one Check and names the Check id (rule 7.2.1). The declaration of the suite names its marker form (rules 7.2.2 and 12.6.5).

Two rules keep this honest.

- A test with no marker is not evidence (rule 7.2.3).
- A marker on code that is not a test is a finding (rule 7.2.4).

### When does a Check pass?

A Check passes only when every enrolled test ran and passed (rule 7.2.5). Three cases cover every result.

| What happened to the enrolled tests | The Check |
| --- | --- |
| Any test failed | fails (rule 7.2.6) |
| None failed, but any was inconclusive, skipped or not run | has no result (rule 7.2.7) |
| Every test ran and passed | passes (rule 7.2.8) |

A package can make passing stricter. It can never make it looser (rule 7.2.9).

Look at the middle row. A skipped test never turns into a pass. The Check has no result, and a Check with no current pass is owed. More on that below.

Sometimes a Requirement is proven by reading files, such as a deployment manifest. Then it gets an ordinary Check, in a suite of whichever tool tests those files. The generic adapter for commands is the fallback when a tool has no adapter yet. Enforcement never replaces such a Check (rule 7.2.10).

### The door rule

A good Check looks at the system the way somebody outside would. The door rule says it in parts.

- A Check can have parts: a test through a door of the system, and tests of one part alone (rule 7.3.1).
- A Check under a Scenario of a capability is never made only of tests of one part alone (rule 7.3.2).
- A test through a door is present once for each place where the part is wired (rule 7.3.3).

The parts of a Check are one Check, not several. One failed test fails the Check (rule 7.3.4).

A mechanism is different. A Check under a Scenario of a mechanism's Requirement can be made only of tests of the mechanism alone. The verification review judges that Check like any other (rule 7.3.5). (not settled yet) The claim of a Check made only of isolated tests says what its tests do not show. It says, for example, that other instances and other wiring are not tested (rule 7.3.6). (not settled yet)

```markdown
## Requirement: one-load-per-key

### Scenario: expired-key-in-one-instance
- Check: hot-key-loads-once
  Suite: api
  The shared reader alone, in one process, against real Redis and Postgres: 200 concurrent reads of an expired key,
  with the shim counting the queries that reach postgres. Exactly one does. Not shown: several instances.
```

This Check tests the reader alone, in one process. Its claim says so, and it says that several instances are not shown. The Requirement talks about each instance. So the verification review will ask whether that gap matters.

### Journeys

A journey is one test that goes through several real operations of the system. It can be a part of several Checks (rules 2.26 and 7.3.7). The claim of each Check that uses it names the stretch of the journey it uses (rule 7.3.7). If one journey fails, every Check that it is a part of fails (rule 7.3.8).

### Reuse

By default, Azimuth reuses a result while its evidence is current (rule 7.4.1). A Check can opt out with `Reuse: never, <reason>`, with the reason on the same line (rules 7.4.2 and 12.6.4). A result of a Check with `Reuse: never` is bound to its run (rule 7.4.3). A failed Check can be deferred, but the core does not say how. The server decides (rule 7.1.9).

### Asking for Checks and reviews

A team asks for Checks and reviews with three declaration lines in `verification.md`: `Checks: required`, `Realization review: required` and `Verification review: required` (rules 9.4.1 and 12.6.6).

- A line at the top of a capability's or a mechanism's `verification.md` covers every Requirement below it. For a capability, that includes nested capabilities. Nothing below can turn it off (rules 9.4.4, 9.4.5 and 12.6.7).
- A line under one Requirement heading covers that Requirement only (rule 12.6.7).
- A review line can have an optional `Focus: <text>` under it. The focus adds to the review. It never replaces the questions of the review (rules 9.4.9 and 12.6.8).

Here is a `verification.md` for the limit Requirement of `payouts`.

```markdown
Checks: required

## Requirement: payout-above-the-limit-is-refused
Realization review: required
Focus: the limit is compared in the same database transaction that records the payout

### Scenario: refusal-moves-no-money
- Check: payout-above-limit-is-refused
  Suite: api
  Through POST /payouts, a payout above the limit gets the answer 422 and the account balance is unchanged. Not shown: the browser.
```

The first line covers the whole capability. The second asks for a realization review of this one Requirement, and the focus tells the reviewer where to look hardest.

Without `Checks: required`, a Scenario with no Check is a gap. Status shows it, and lint does not report it (rule 9.4.8). With `Checks: required`, lint reports it (rule 9.4.6). Nobody has to write a `verification.md`. It stays optional (rule 12.6.3), and the default is that no Check and no review is required (rule 9.4.3).

---

## 9. The general picture

Now that the files, the realization and the Checks are in place, look at the whole frame at once. This section is a picture, not a rule. The Azimuth Specification marks it informative (section 7.6).

Two structures cross the project.

The intent structure says what the system does. Capabilities say what users see the system do. Mechanisms say what the system does inside, where users do not see it. Patterns hold intent written once and used by many Requirements.

The ownership structure says who is responsible for which code. Repositories hold areas. A person lists the folders and files of each area in `repository.toml`. Tools find the classes and methods inside them. Components are what runs, and each is built from areas.

Neither structure follows the other (rule 3.3.2). One Requirement can reach several areas.

The matrix below puts Requirements in rows and areas in columns. A cell says how that Requirement reaches that area.

| Requirement / area | `website` | `payouts-api` | `payouts-db` | `payouts-cache` |
| --- | --- | --- | --- | --- |
| `payout-summary-is-fresh` (capability) | `Link: route GET /payouts/summary, website (server) to payouts-api` | the other end of the same link; the suite `api` of its Checks lives here | `Resource: table payouts, in payouts-db` | `Resource: keyspace payout-summary, in payouts-cache` |
| `one-load-per-key` (mechanism `shared-cache`) | | `File: src/Caching/CachedReader.cs, in payouts-api`; the suite `api` of its Check lives here | `Resource: table payouts, in payouts-db` | `File: payouts-cache.conf, in payouts-cache` |

The matrix shows four things.

- The cells are realization. `Link:`, `Resource:` and the code lines are the only things that connect a row to a column (rules 6.1.3 and 6.5.1). An empty cell is normal (rule 6.2.9).
- Evidence crosses the matrix too. A Check stands under a Scenario, which belongs to a row (rule 7.1.2). The Check belongs to a suite, which belongs to an area, which is a column (rules 7.1.4 and 3.1.5).
- Each structure changes on its own. Moving a file inside its area changes no Requirement (rule 3.3.2). Rewording a Scenario changes no area.
- Structure profiles make the columns finer. A profile finds the classes and methods inside an area, and it resolves a cell down to them (rules 10.3.2 and 6.5.1).

---

## 10. Patterns and origins

Many Requirements need the same thing to hold. Writing it again each time invites drift. Azimuth lets a team write it once and use it many times.

### The pattern

A pattern is a definition of intent that many Requirements reuse. A Requirement refers to it with `Pattern:` and `Fill:` lines (rule 2.41). The Azimuth Specification defines the pattern itself. It is not a form (rule 8.2.1). A pattern holds no Requirement and has no id (rule 8.2.1). It is a folder `azimuth/patterns/<name>/` (rule 12.2.5).

Its `intent.md` starts with `# Pattern: <name>` (rule 12.7.1). Under that heading come `Term:` lines, then the statement of what has to hold, then `## Scenario: <id>` headings (rule 12.7.2). A term is a word that each use fills in (rule 2.43). A term line looks like `Term: <word>. <definition>` (rules 8.2.5 and 12.7.3). Inside the pattern's text, the term is written in italics, as `*word*`, and the marked words match a term exactly (rules 8.2.6 and 12.7.4).

```markdown
# Pattern: bounded-staleness
Term: data. what readers see
Term: freshness bound. how long a change can take to reach every reader

After *data* changes, every reader sees the change within *freshness bound*, and no later read shows the older value.

## Scenario: change-reaches-readers-within-the-bound
A reader has seen *data*. *data* changes.
Within *freshness bound* the reader sees the change, and no later read shows the older value.
```

A pattern has no `realization.md` (rules 8.2.8 and 12.2.7). Its `verification.md` holds, under each Scenario, the claim as plain prose with no Check id and no suite (rules 8.2.7 and 12.7.5). A pattern has no evidence of its own, and Azimuth never shows it as proven. It shows the status of each use instead (rule 8.2.9). A person approves a pattern once (rule 8.2.11).

A pattern serves Requirements in capabilities and in mechanisms alike (rule 8.2.12). If a project copies a pattern from elsewhere, the project owns it from then on. It has no pin, no version and no update (rule 8.2.10).

### The use

A use is a Requirement that names a pattern and fills in its terms (rule 2.42). It has a `Pattern: <name>` line, and it can stand in a capability or in a mechanism (rules 8.3.1 and 12.7.6). It has its own Requirement id (rule 8.3.2). For each term it has one `Fill: <term>. <what it is here>` line (rules 8.3.3 and 12.7.7). It can add prose, declarations and Scenarios of its own (rule 8.3.4). It never removes, replaces or rewords anything of the pattern (rule 8.3.5).

```markdown
## Requirement: payout-summary-is-fresh
The summary also loads when the cache that holds it is down.
Pattern: bounded-staleness
Fill: data. a customer's payout summary
Fill: freshness bound. one second

### Scenario: summary-loads-while-the-cache-is-down
The summary cache cannot be reached. A customer opens the summary.
The summary shows current figures within two seconds.
```

This is the Requirement we met before. It uses `bounded-staleness`. It fills in two terms and adds a Scenario of its own.

Lint reports a filling for a term the pattern does not have. It also reports a term that has no filling (rule 8.3.6). (not settled yet)

Each Scenario that the pattern gives a use gets a Check that belongs to the use, with its own id and its own suite (rule 8.3.7). A Check with no prose takes the pattern's claim. A Check with prose makes its own claim (rule 8.3.8). In the example above, `summary-change-reaches-readers-within-one-second` is the use's Check for the pattern's Scenario. The pair of the use's id and the Scenario's id identifies a pattern's Scenario inside a use (rule 8.3.9).

### Assembly

The core puts the pieces together. It assembles each use into one Requirement, in this order (rule 8.4.1):

1. the pattern's statement and Scenarios, each term followed by the use's filling;
2. the use's own prose and Scenarios;
3. the use's Checks.

Every command that reads intent reads this assembled Requirement (rule 8.4.2). A term is followed by its filling. The filling does not replace it (rule 8.4.3). The core never writes an assembled Requirement back into the files (rule 8.4.4). `verification.md` carries no mark of the pattern, and the assembled view shows a use whole (rule 8.4.5). The assembly has no conditions, loops or computed values (rule 8.4.6). (not settled yet)

The assembled text of `payout-summary-is-fresh` reads: "After data (a customer's payout summary) changes, every reader sees the change within freshness bound (one second), and no later read shows the older value." Then comes the Scenario of the pattern, then the use's own Scenario.

People approve the assembled text, and evidence is tied to it (rules 2.38 and 10.2.1). That is why a change to a pattern reaches its uses, as the second half of this story shows.

Azimuth never shows a pattern as proven. It shows the status of each use (rule 11.5).

### Origins and forms

An origin is a record. A pattern use or a form instance leaves it on each Scenario it produces (rule 2.39). The core reads origins when it assembles text and when it decides what is stale (rule 2.39). It knows how origins nest (rule 8.1.1), and an origin can stand inside another origin (rule 8.1.5).

Each use of a pattern leaves an origin on each Scenario it produces (rule 8.1.4). So the pattern and the form are two sources of origins. Only a package defines a form.

A form is a way of writing that expands into Scenarios, such as a state model or a decision table. A package can define forms (rules 2.40 and 8.1.2). Each written instance of a form leaves an origin on each Scenario it produces (rules 8.1.3 and 8.5.1).

Every origin keeps four limits: it only adds, terms are followed and not replaced, nothing assembled is written back to the files, and it holds no logic (rule 8.1.6). (not settled yet)

The Azimuth Specification does not yet say how a kind of form is defined, what its syntax is, or how its rows give Scenarios their ids (rules 8.1.7 and 8.5.2).

---

## 11. The kinds of evidence

Evidence is a Check result, an enforcement result, or a review (rule 2.31). Azimuth has these three kinds (rule 9.1.1). (not settled yet)

| Kind | What it shows |
| --- | --- |
| Check | tests ran and passed for a claim about a Scenario (rule 9.1.2) |
| Enforcement | a structure rule holds (rule 9.1.3) |
| Review | what a person or an agent judged about intent, realization or verification (rule 9.1.4) |

An approval ties to evidence, but it is not a kind of evidence. It is a person accepting one text (rule 2.37).

### Kinds of Check

A test is anything an adapter can list, run and report on (rules 2.23 and 9.1.5). A probe and a scan are tests too. So a Check can show much more than a unit test does. Here are the kinds, each with an example from `payouts`.

| Kind of Check | Example |
| --- | --- |
| A test through the API | A payout above the limit is refused and the balance is unchanged. |
| A browser test | The customer sees why the payout was refused. |
| A test of two requests at once | Two payouts sent together cannot both pass the limit. |
| A load test | 200 readers ask for one expired item, and the database gets one query. |
| A probe of the running system (not available yet) | From outside the network, the payouts database does not answer. |
| A scan (not available yet) | The payouts API image has no known critical vulnerability. |
| A script over configuration (not available yet) | The cluster lets the API reach the database, and nothing else can. |
| A script over the logs (not available yet) | Fewer than 1 in 1,000 payout requests to the bank time out in a day. |
| A reading of what a product job left | The nightly reconciliation left no unmatched payout. |

Azimuth runs the four rows marked "not available yet" through the command adapter. This version does not have the command adapter yet (rule 9.5.1).

The command adapter runs any executable file in the folder of a suite that carries a marker comment (rules 9.5.1 and 9.5.3). Each file is one test (rule 9.5.2). The exit code of the file is the result: 0 is passed, 2 is not run, and any other code is failed (rule 9.5.4). What the file printed is the reason of a not-run result (rule 9.5.5). The adapter reports the first attempt and does not retry (rule 9.5.6). A script fails on its own when it examined nothing. For example, the log script fails when it read no lines.

Reporting the context that the components applied is an optional capability of every adapter (rule 9.5.7). Without it, a Check whose Scenario carries a condition is owed, with the reason "context not applied" (rule 9.5.8). The command adapter has the capability for files that start the components they test (rule 9.5.9). So a script that starts the system itself can serve a condition. A script that reads a running system cannot (section 13 of the Azimuth Specification). The settings of a script, such as the threshold, are part of the test. Changing them is editing a test.

An agent can read the logs to find what nobody wrote down yet. What it finds becomes a Scenario, not evidence. A Check backs the Scenario from then on.

### Enforcement and structure profiles

A structure profile is a part of a package. It defines structure kinds, gives each a role, and states rules (rule 2.27). A project does not need one (rule 9.2.2). We always write the name whole, never "profile" alone (rule 9.2.3). A profile can publish the component sides and the link kinds it knows (rule 9.2.8).

An enforcer proves each structure rule (rule 9.2.4). An enforcer is a command with one kind of report: pass or fail, items examined, and violations (rule 9.2.5). A structure rule can be held at one of three levels: the compiler, a static enforcer, or a dynamic enforcer. Use a static enforcer where the structure rule can be seen in the code (rule 9.2.6). A package that ships an enforcer also ships examples that break each structure rule, and the enforcer reports every one (rule 9.2.7).

Why have profiles at all? When a profile reads an area, Azimuth sees the real graph of the code. Lint then checks link lines and `Mechanism:` lines against that graph. Azimuth can also narrow the files that count when it asks whether evidence is still current (rule 10.3.2). With no profile, people and reviewers do that work.

### Reviews

There are two reviews. Each judges one thing.

The realization review judges the code. It always asks four questions (rules 9.3.11 and 2.29).

1. Are the anchors complete? Does anything the entry needs lie outside them (rule 9.3.3)? (not settled yet)
2. Does the code follow each choice of the realization entry (rule 9.3.1)?
3. Does the code at the anchors do something that nothing in the intent asks for (rule 9.3.2)?
4. Does the code do what each Scenario says (rule 9.3.12)? The review asks it with Checks or without them.

The verification review judges the Checks: whether the Checks of a Requirement, taken together, show that the Requirement holds (rules 2.30 and 9.3.4). It reads the code too, to find what the Checks miss (rule 9.3.13). (not settled yet)

Both reviews can notice the same spot and report different faults. Say a Scenario of the limit Requirement says a payout at or above the limit is refused. The code lets a payout exactly at the limit through. The realization review reports a bug: the code does not do what the Scenario says. The verification review reports a gap: no Check tries a payout exactly at the limit.

A team asks for a review in `verification.md`, with `Realization review: required` or `Verification review: required`. A Requirement of a mechanism asks for the same two as any other Requirement (rule 9.4.1).

A review records its outcome, its reviewer, the digest of each part it covered, and its issues (rule 9.3.7). It holds no free notes. If a later reader needs something, it becomes a choice (rule 9.3.8).

The default reviewer is an agent that did not write the code, in a fresh session. A person can always review (rule 9.3.9). (not settled yet) A project can declare a further kind of review. It picks the parts of that review only from the fixed list of parts (rule 10.5.2). (not settled yet)

---

## 12. When evidence stays current, goes owed or goes stale

This part of the story makes Azimuth more than a checklist. A pass that was true last month says little if the code changed since. Azimuth ties each piece of evidence to the content it came from, and it checks again.

### Parts and digests

Every kind of evidence declares the parts it depends on (rule 10.1.1). (not settled yet) A part is one kind of thing that could change a piece of evidence (rule 2.32). A digest is a value computed from the content of one part. It is written with the name of the scheme that made it (rule 2.33).

- The tools compute a digest from content alone (rule 10.1.2). (not settled yet)
- Every digest names its scheme. Two digests from different schemes are never equal (rule 10.1.3).
- When a piece of evidence is made, it records the digest of each of its parts (rule 10.1.4).
- The digest of a file is the object id that git gives it (rule 10.1.9).

A piece of evidence is current if and only if each recorded digest equals the present digest of the same part (rule 10.1.5). (not settled yet) When it is not current, an implementation names each part whose digest differs (rule 10.1.6). So a person learns what changed, not only that something did.

Validity follows content, not commits. Equal digests make evidence current on any branch and after any revert (rule 10.1.7).

### Owed and stale

Two words name the broken cases.

- A Check with no current pass is owed (rules 2.35 and 10.1.8).
- A review or an approval that is not current is stale (rules 2.36 and 10.1.8).

A Check is owed because it has something to produce: a pass. A review or an approval is stale because it judged one version of a text, and the text has changed.

### The parts of each kind of evidence

Rule 10.5.1 lists the parts of each kind. (not settled yet)

| Kind of evidence | Parts |
| --- | --- |
| Check result | the claim, assembled; the marked tests; the code the tests reach; the environment; the method |
| Approval | the approved text |
| Realization review | the Requirement, assembled; its realization entry; the code at its anchors |
| Verification review | the claims; the marked test files; the measuring code |
| Enforcement result | the structure rule; the units it ranges over |

A second table says what each part holds.

| Part | What it holds |
| --- | --- |
| Claim | the claim text followed by its effective condition, normalized |
| Tests | the files of the marked tests |
| Code reached | the code part, defined by rule 10.3 |
| Environment | the name of the environment in which the tests ran |
| Method | how the evidence was measured: the schemes, the providers, the structure profile |
| Realization entry | the lines and choices of the entry, including its `Mechanism:` lines |
| Anchors | the units that the code lines of a mechanism name, or for a Requirement of a capability, the code that a link or a resource line points to (not settled yet) |
| Measuring code | the code that decides what a test observes |

### Parts made of text

Azimuth digests the parts made of intent over their assembled text (rule 10.2.1). (not settled yet) It cleans model text first: Unicode form NFC, every line ending LF, spaces and tabs removed from line ends, and nothing else changed (rule 10.2.2). So a stray space at the end of a line makes nothing stale.

An approval depends only on the text a person approved. For a definition, that is its own text. For a use, it is its fillings and its own text (rule 10.2.3). (not settled yet)

A change to a pattern makes the approval of that pattern owed. By itself it does not make the approval of a use owed (rule 10.2.4). (not settled yet) The approval of a use depends on its fillings and its own text, so it stands until someone changes them.

The Checks of the uses follow other rules. A Check of a use with no prose of its own has the pattern's claim as its claim part, with each marked term followed by the use's filling. A Check with prose has its prose alone (rule 10.2.5). When a pattern's claim changes, every Check that takes it, in every use, becomes owed. When a filling changes, the Checks of that use whose claim marks the term become owed (rule 10.2.6). When a person adds, renames or removes a term in a pattern, lint reports every use until each use is brought in line (rule 10.2.7).

### Parts made of code

Which code does a Check reach? There are two cases.

- With no structure profile reading the area, a code part includes every file of the repository (rule 10.3.1). This is blunt but safe.
- With a structure profile reading the area, an implementation can narrow a code part to the units the profile finds (rule 10.3.2). (not settled yet) A narrowed part still includes every file whose change could alter what the evidence shows (rule 10.3.3). (not settled yet) If the provider cannot tell whether a file matters, the part includes the file (rule 10.3.4). (not settled yet)

A file that git ignores is never part of any code part (rule 10.3.5).

### Chains stop at the edge

Using a mechanism does not tie your evidence to the content of that mechanism.

- A `Mechanism:` line is part of the realization entry that holds it (rule 10.4.1). (not settled yet)
- The content of a mechanism that a Requirement names is not a part of any evidence of that Requirement (rule 10.4.2). (not settled yet)
- The code of a named mechanism can be a part of the code part of a Check, when the Check's tests reach it (rule 10.4.3). (not settled yet)
- A change inside a mechanism does not make the evidence of the Requirements that name it not current. The one exception is a part that the evidence has in its own right (rule 10.4.4). (not settled yet)

This agrees with rule 6.4.3 and with the two status rules for mechanism chains (rules 11.6 and 11.7). Each Requirement answers for itself.

### Worked example: edits to payouts

The Azimuth Specification gives a table of examples (section 10.6). Here is the same ground, told as edits to `payouts`.

**Edit 1. Someone rewrites a Fill line.** They change `Fill: freshness bound. one second` to `two seconds` in `payout-summary-is-fresh`.

- The approval of the use depends on its fillings, so it goes stale (rule 10.2.3). (not settled yet)
- The pattern's claim marks the term `freshness bound`. So a Check of this use that takes the pattern's claim now has a claim part that reads "two seconds". Its recorded digest differs, and the Check is owed (rules 10.2.5, 10.2.6, 10.1.5 and 10.1.8).
- A Check of the use whose claim does not mark that term is not owed by this edit (rule 10.2.6).

The edit changed what has to hold. So both the person's approval and the proof go out of date.

**Edit 2. Someone renames a term of the pattern.** They rename the term `data` in `bounded-staleness`.

- The approval of the pattern is owed (rule 10.2.4). (not settled yet)
- Lint reports every use, because the filling `data` now matches no term. It keeps reporting until each use is brought in line (rules 8.3.6 and 10.2.7).
- This edit alone does not make the approval of any use owed (rule 10.2.4). (not settled yet)

**Edit 3. Someone changes the claim of the pattern.** They reword the claim of `bounded-staleness`. The Checks that take it become owed in every use. The verification review of every use goes stale (rule 10.2.6 and section 10.6).

**Edit 4. Someone changes the text of a Scenario of `payout-summary-is-fresh`.** Its approval, its realization review and its verification review go stale. No Check becomes owed, because the text of a Scenario is not part of a Check's claim part (section 10.6 and rule 10.5.1).

**Edit 5. Someone edits a line of `shared-cache`'s `realization.md`.** The realization review of the Requirements of `shared-cache` goes stale (section 10.6). The realization review of `payout-summary-is-fresh` does not. Its entry holds only the line `Mechanism: shared-cache`. The content of a named mechanism is not a part of the naming Requirement's evidence (rules 10.4.2 and 10.4.4). (not settled yet)

**Edit 6. Someone edits a file that the tests of `hot-key-loads-once` reach.** The Check `hot-key-loads-once` has a part called the code reached. One file in it changed, so the recorded digest differs, and the Check is owed (rules 10.1.5 and 10.1.8). Azimuth names the part that differs (rule 10.1.6).

**Edit 7. A unit starts to use the keyspace `payout-summary`.** The entry of `payout-summary-is-fresh` names that keyspace as a resource. The realization review of that Requirement goes stale. No Check becomes owed (rule 6.3.8 and section 10.6).

**Edit 8. Someone edits a file in `website`.** Say no structure profile reads that area. Then the code part of every Check is the whole repository (rule 10.3.1). So every Check whose code part is the whole repository becomes owed. That is the price of having no structure profile. Azimuth cannot show that the file did not matter, so it assumes it could have (rule 10.3.4). (not settled yet)

One last case. Someone reverts an edit. The digests equal the recorded ones again. The evidence is current with no new run (rule 10.1.7).

---

## 13. Status

Status belongs to Requirements. It is what an implementation reports about a Requirement, from the evidence it holds. It says what evidence exists and whether that evidence is current. It does not say the code is correct.

### Proven and incomplete

A Requirement is proven when three things are true (rule 11.1).

1. Each of its Scenarios has a Check.
2. Each of those Checks has a current pass.
3. Every review required of it is recorded and current.

A Requirement that is not proven is incomplete (rule 11.2). A mechanism has no status of its own. Its Requirements have the status (rule 11.4). (not settled yet) A pattern is never shown as proven. Its uses show their own status (rule 11.5).

The status of a Requirement does not depend on the mechanisms it names (rule 11.6). The same holds for a Requirement of a mechanism and the mechanisms that its `realization.md` names (rule 11.7). (not settled yet) Say one Requirement of `shared-cache` is incomplete. Then `payout-summary-is-fresh` can still be proven. Each answers for its own evidence.

### What a person sees

A Check that ran has passed or failed. Passed means the tests show the claim holds. Failed means they show it does not. Sometimes a run settles nothing, for example when a test cannot reach the database. Then the Check is owed, and it says why. A Check is owed again as soon as the code or text its result came from changes.

A Check is passed, failed or owed. A passed Check shows as run now or as kept (rule 11.8). An owed Check gives its reason. The reasons are: an input changed, never run, deferred by the lane, cannot run here, failed on these inputs, inconclusive, contradicted, the start-up guard is owed, expired, no result, context not applied, or runs in CI (rule 11.9).

A review is either not reviewed or owed, and an owed review gives its reason (rule 11.10). Where no approval is recorded, status says "approval: not recorded" (rule 11.11).

A Requirement or a Scenario whose `Context:` condition is false in a deployment reads "Not applicable here". No evidence is owed there (rule 11.12).

Three rules keep the display honest.

- A mark that weakens a pass shows next to the pass. Nobody hides it (rule 11.13).
- A Scenario with no Check at all shows as having no Check (rule 11.14).
- The word "proven" names a status. It never claims correctness (rule 11.3).

---

## 14. The whole story once more

Walk through `payouts` from the start.

1. The team writes `azimuth/project.toml` and one `repository.toml` per repository. They name the areas and components (rules 3.1 and 3.2).
2. They write product intent: Requirements with Scenarios, in the `intent.md` of a capability (rules 4.1.1, 4.4.1 and 12.5.1).
3. Where code keeps something true inside the system, they write a mechanism. Its `intent.md` holds Requirements with Scenarios, in the same shape (rules 5.1.3 and 5.2.4).
4. Where many Requirements need the same thing to hold, they write a pattern once. Each Requirement then writes a use (rule 12.7.6).
5. They write realization: links, resources, code lines, and choices with reasons (rule 6.7.1).
6. They write Checks in `verification.md`, name the suite, and mark tests (rules 12.6.1 and 7.2.1).
7. The tools assemble the uses (rule 8.4.1) and digest the parts (rule 10.1.2). They run tests and enforcers. They record the digests with each result (rule 10.1.4).
8. Reviewers judge the realization and the verification. People approve the intent text (rules 9.3.1, 9.3.4 and 4.4.5).
9. Status shows, for each Requirement, which evidence exists and whether it is current (rule 11.1).
10. When something changes, the digests differ. The evidence goes owed or stale, and the tools name the part that changed (rules 10.1.6 and 10.1.8).

A person who reads status never has to wonder whether a green mark is old. If it shows as passed, it is current. If it is not, the status says so and says why.

---

## 15. What this draft does not cover yet

Section 13 of the Azimuth Specification lists what it leaves out. It states no rules. The list is:

- execution contexts: the product keys a component reads and reports;
- shims: the program per component that reports and sets values (rule 2.45);
- the Azimuth Collector: the one-shot reader of components in a deployment;
- the server: records, pages, merge gate, grants, runners and the work log;
- deployments and releases;
- running systems: a Check that reads a running system cannot carry a condition;
- lanes and gates: what runs when;
- changes and initiatives, including the plan of a change (rule 2.46);
- packages: their format, pinning, distribution and adoption by an agent;
- sessions of manual testing;
- kinds of form, such as state models and decision tables;
- challenges: attacks on Checks and on code;
- attention and questions;
- the catalogue of lint findings, and the commands of the command line;
- components that sit in their own files;
- the deferral of a failed Check.

Several words in the story above point into this list: lane, shim, kept, deployment and the start-up guard. The Azimuth Specification does not yet say fully what they mean.
