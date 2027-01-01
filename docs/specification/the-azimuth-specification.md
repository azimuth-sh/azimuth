# The Azimuth Specification

Status: Draft 0.1, first reading draft. Every section is at stability level Development.

Azimuth is an open specification of intent and evidence, with its toolkit. Its headline is "Evidence that agent-written code meets its intent."

This document is the formal form of that specification. A second document, "The Azimuth Specification Explained", is the narrative form.

## How to read the source tags

Every numbered rule ends with one tag. The tags are a drafting aid for the maintainer and are removed before publication.

| Tag | Meaning |
| --- | --- |
| `[D:n]` | Stated in `docs/design.md` on main, at line n |
| `[L:n]` | A leaning the maintainer agreed to, in the exploration's `request.md` at line n |
| `[P:n]` | Proposed by the agent in the exploration and not agreed. `request.md` line n |
| `[A]` | A fill-in written for this draft. Nobody decided it |

Where `design.md` and a later agreed leaning disagree, the leaning wins and the rule carries the `[L]` tag.

## Contents

1. Conventions
2. Terms
3. The project
4. Product intent
5. Engineering intent
6. Realization
7. Verification
8. Origins
9. Evidence kinds
10. Evidence validity
11. Status
12. The written form
13. Not covered by this draft

The order follows what a new reader needs. Sections 2 to 11 are the data model. Section 12 is the written form. The project comes before intent, intent before what backs it, and evidence before the rule that says when evidence goes out of date.

---

## 1. Conventions

Status: Development.

This section says how the document is written and what it means for an implementation to follow it.

| # | Rule | Source |
| --- | --- | --- |
| 1.1 | The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED, NOT RECOMMENDED, MAY and OPTIONAL in this document are to be read as described in BCP 14 (RFC 2119, RFC 8174) when, and only when, they appear in capitals. | `[A]` |
| 1.2 | The standard is named "the Azimuth Specification", always written whole. | `[L:588]` |
| 1.3 | The word "specification" means only the Azimuth Specification. No file carries that name. Product intent and engineering intent name where a Requirement stands, not two kinds of element. | `[L:588]`, `[L:682]`, `[L:762]` |
| 1.4 | A numbered statement of this document is called a rule. The word "Requirement" is reserved for the Azimuth term in section 4. | `[A]` |
| 1.5 | The Azimuth Specification has two forms: this formal form, and a non-normative narrative form named "The Azimuth Specification Explained". | `[L:590]` |
| 1.6 | The narrative form MUST cite each rule it explains by its number. | `[L:590]` |
| 1.7 | A passage of the narrative form MUST be marked stale when a rule it cites changes. | `[L:590]` |
| 1.8 | Every section of this document has one stability level. The levels are Development, Stable and Deprecated. | `[A]` |
| 1.9 | A section at level Development MAY change in any way, including by removal of a rule, without notice. | `[A]` |
| 1.10 | A section at level Stable MUST change only in ways that keep an implementation that follows it conforming. | `[A]` |
| 1.11 | Every section of this draft is at level Development. | `[A]` |
| 1.12 | An implementation is a program that reads an Azimuth model and the declarations of a project, or writes them, or computes evidence or status from them. | `[A]` |
| 1.13 | An implementation conforms to a section when it follows every MUST, MUST NOT, REQUIRED, SHALL and SHALL NOT rule of that section. | `[A]` |
| 1.14 | An implementation MUST state which sections it claims to conform to. | `[A]` |
| 1.15 | An implementation MAY offer more than this document describes, and it MUST NOT contradict a rule of a section it claims. | `[A]` |
| 1.16 | See 12.4.8. | |
| 1.17 | The prose of the model MAY be written in any language. | `[D:3696]` |
| 1.18 | Examples in this document are informative. They use one invented product, `payouts`, and a rule is never taken from an example alone. | `[A]` |
| 1.19 | A word MUST be capitalized in prose when it names an element that evidence is held against: Requirement, Scenario and Check. Every other word MUST be written in lower case, also one that a structure word introduces: capability, mechanism, pattern, term, choice, area, component, model. The two reviews are lower case: realization review and verification review. | `[L:609]`, `[L:696]`, `[L:736]`, `[A]` |
| 1.20 | The Azimuth Specification has two layers: a data model and a written form. | `[L:753]` |
| 1.21 | The data model is sections 2 to 11. It says what each element is and what it holds, and it uses no syntax. | `[L:753]` |
| 1.22 | The written form is section 12. It says how the data model is written in files. | `[L:753]` |

---

## 2. Terms

Status: Development.

This section is the one glossary. Each entry gives Azimuth's own definition and nothing else. Each term is used in the rest of the document with exactly this meaning.

| # | Term | Definition | Source |
| --- | --- | --- | --- |
| 2.1 | Project | Everything Azimuth treats as one product. | `[D:661]` |
| 2.2 | Repository | One git repository of the project. | `[D:662]` |
| 2.3 | Area | An ownership namespace, owned by exactly one repository. It holds paths of that repository, or is a namespace inside an external component, or both. | `[D:663]`, `[L:457]` |
| 2.4 | Component | Something that runs. Every component has at least one area. | `[D:665]`, `[L:456]` |
| 2.5 | External component | A component that nobody in the project builds, such as a database, a broker, a cache or a bank. | `[L:456]` |
| 2.6 | Component side | A named part of a component, such as `browser` or `server`, whose code reaches the other parts only over a link. | `[L:415]`, `[P:412]` |
| 2.7 | Capability | A named group of Requirements about what the system does for somebody outside it, with what backs them. Capabilities nest at any depth. | `[D:3710]`, `[L:685]` |
| 2.8 | Intent | What people approve: a Requirement, a Scenario or a pattern. | `[A]` |
| 2.9 | Product intent | A Requirement that stands in a capability. It speaks for somebody outside the system, as they meet it. Operators, marketing and sales are roles of product intent. | `[L:682]`, `[L:635]`, `[P:678]` |
| 2.10 | Engineering intent | A Requirement that stands in a mechanism. It speaks for the components of the system, or for other intent that names the mechanism. | `[L:682]`, `[L:637]`, `[P:678]` |
| 2.11 | Requirement | A statement of what must hold. It speaks about intent, whether product intent or engineering intent. | `[D:546]`, `[L:682]` |
| 2.12 | Scenario | One concrete case of a Requirement. | `[D:549]` |
| 2.13 | Mechanism | A promise that components of the system rely on, kept by units of code or configuration wherever they live. It holds Requirements. | `[L:678]`, `[P:625]`, `[L:637]` |
| 2.14 | (removed) | See 2.10. | |
| 2.15 | Realization entry | The links, resources, mechanisms and choices that belong to one Requirement. | `[A]` |
| 2.16 | Link | A named way two components talk, such as a route or a message. | `[L:427]` |
| 2.17 | Resource | A named thing that exists apart from the code that uses it, such as a table, a queue, a keyspace or a content folder. Code units are never resources. | `[L:421]` |
| 2.18 | Unit | A part of the code or configuration that a mechanism is made of: a file, a folder, or a unit a structure profile derives, at any grain. | `[L:661]`, `[L:662]` |
| 2.19 | Choice | How the team built something, and why, kept in the realization of a Requirement or a mechanism. It can change without anyone approving the intent again. A decision note in an initiative is a dated record of what people decided. | `[D:3250]`, `[P:573]`, `[L:736]` |
| 2.20 | Door | A place where somebody outside the system enters it: a route, a page, a message, the start of a component. | `[A]` |
| 2.21 | Check | One claim about a Scenario, verified by marked tests. | `[D:699]`, `[L:678]` |
| 2.22 | Claim | The prose of a Check that says what its tests show. | `[D:699]` |
| 2.23 | Test | Anything an adapter can list, run and report on. A probe and a scan are tests. | `[D:793]`, `[L:796]` |
| 2.24 | Marker | The text on a test that enrolls it in a Check. | `[D:723]` |
| 2.25 | Suite | A declared group of tests, held by one area. | `[D:667]`, `[D:899]` |
| 2.26 | Journey | One test that goes through several real operations of the system and may be a part of several Checks. | `[D:840]` |
| 2.27 | Structure profile | A package part that defines structure kinds, maps each to a role and states structure rules. The bare word "profile" is not used. | `[D:2558]`, `[L:507]` |
| 2.28 | Enforcer | A command that proves one structure rule and gives a uniform report. | `[D:2558]`, `[D:2581]` |
| 2.29 | Realization review | A review that judges whether the code follows the choices of a realization entry. | `[D:3189]`, `[L:736]` |
| 2.30 | Verification review | A review that judges whether the Checks of a Requirement are adequate. | `[D:2990]` |
| 2.31 | Evidence | A Check result, an enforcement result, or a review. | `[P:394]` |
| 2.32 | Part | One kind of thing that could change a piece of evidence. | `[D:1024]` |
| 2.33 | Digest | The value computed from one part's content, written with the name of its scheme. | `[D:1030]`, `[D:1109]` |
| 2.34 | Current | Said of evidence whose recorded digests all equal the present ones. | `[P:596]` |
| 2.35 | Owed | Said of a Check that has no current pass. | `[D:994]` |
| 2.36 | Stale | Said of a review or an approval that is not current. | `[D:3150]` |
| 2.37 | Approval | A person's acceptance of one text. | `[D:3727]` |
| 2.38 | Assembled text | The text of an element of intent after the core has joined every origin into it. | `[D:3862]`, `[P:596]` |
| 2.39 | Origin | The record that a pattern use or a form instance leaves on the Scenarios it produces. The core knows origins as the one record that assembly and staleness read. | `[L:688]`, `[L:347]` |
| 2.40 | Form | A kind of writing that a package defines and that expands into Scenarios, such as a state model or a decision table. | `[L:688]`, `[L:347]` |
| 2.41 | Pattern | A reusable definition of intent, used by reference: a use names the pattern and fills its terms. It has no Requirement and no id. | `[L:688]`, `[L:583]` |
| 2.42 | Use | A Requirement that names a pattern and fills its terms. | `[D:3826]` |
| 2.43 | Term (of a pattern) | A word of a pattern that each use fills in. | `[D:3810]` |
| 2.44 | Filling | What a use gives for one term of its pattern. | `[D:3826]` |
| 2.45 | Shim | The per-component program that reports for a component. Its rules are outside this draft. | `[L:506]` |
| 2.46 | Plan | The file of one change that proposes choices and units. Its rules are outside this draft. | `[D:3296]`, `[L:736]` |
| 2.47 | Model | The whole account written in Azimuth's form: every capability, mechanism and pattern of the project. | `[L:608]`, `[L:685]` |
| 2.48 | System | Every component the project declares, external components included. | `[P:625]` |
| 2.49 | Structure rule | A rule of a structure profile, proven by an enforcer. | `[D:2558]`, `[L:732]` |
| 2.50 | Data model | What each element is and what it holds, with no syntax. | `[L:753]` |
| 2.51 | Written form | How the data model is written in files. | `[L:753]` |
| 2.52 | Verification | What the team writes about how evidence is made: the Checks, each with its claim and its tests, in `verification.md`. A Check is not evidence; its result is. | `[L:762]` |

---

## 3. The project

Status: Development.

This section says what a project is made of and how its elements are named.

### 3.1 Project, repository, area

Areas say who is responsible for which code. A person lists the folders and files of each area in the declaration of its repository (see 12.3.2). Tools find the classes and methods inside them.

How many repositories a project has, and where their borders run, is a decision about how people organize work. It can change: a repository splits, or two merge. Areas stay. The model names areas, never repositories, so a split only changes which repository lists an area.

| # | Rule | Source |
| --- | --- | --- |
| 3.1.1 | A project MUST have one or more repositories. | `[D:662]` |
| 3.1.2 | A project MUST have exactly one model repository. | `[D:1832]` |
| 3.1.3 | The topology of the project, which is its repositories, areas and components, MUST be declared in the model repository and nowhere else. | `[D:1832]` |
| 3.1.4 | Every repository MUST state its own name, the name of the model repository, and the mounts of its areas. | `[D:1787]` |
| 3.1.5 | An area MUST be owned by exactly one repository. | `[D:663]` |
| 3.1.6 | Every file of a repository MUST belong to exactly one area of that repository. | `[D:679]` |
| 3.1.7 | The areas of one repository MUST NOT overlap. A mount is a folder or a single file. | `[D:684]` |
| 3.1.8 | An area MAY mount nothing, when it is a namespace inside an external component and the project keeps no files for it. | `[L:457]` |
| 3.1.9 | An area name MUST be unique in the project. | `[A]` |
| 3.1.10 | A repository MAY own any number of areas. | `[L:714]` |
| 3.1.11 | A declaration in the model MUST name an area, never a repository. | `[D:2438]`, `[D:2443]`, `[L:716]` |
| 3.1.12 | A record of what happened to a commit MUST keep the repository and the path. | `[D:2439]`, `[L:716]` |

### 3.2 Components

| # | Rule | Source |
| --- | --- | --- |
| 3.2.1 | A component MUST have a name that is unique in the project. | `[D:1914]` |
| 3.2.2 | A component MUST name at least one area. | `[D:1917]`, `[L:456]` |
| 3.2.3 | An external component MUST be declared like any other component, with areas. | `[L:456]` |
| 3.2.4 | One external component MAY have several areas. Several databases of one Postgres component are several areas of it. | `[L:457]` |
| 3.2.5 | The project file SHOULD NOT carry a flag that marks a component as external. | `[P:459]` |
| 3.2.6 | A component MAY declare sides. | `[L:416]` |
| 3.2.7 | A component side MAY qualify the component at an end of a link. | `[L:415]` |
| 3.2.8 | The sides of a component that a structure profile reads MUST be among the sides the profile publishes. | `[L:417]` |
| 3.2.9 | The sides of a component with no structure profile MAY have any names. | `[L:417]` |
| 3.2.10 | A component with no sides has no sides to name. It MUST NOT be given a side at an end of a link. | `[A]` |

### 3.3 Capabilities and mechanisms

| # | Rule | Source |
| --- | --- | --- |
| 3.3.1 | A capability MAY contain capabilities, at any depth. | `[D:3710]`, `[D:1784]`, `[L:685]` |
| 3.3.2 | The capability tree follows what the system does. It MUST NOT be required to follow areas. | `[D:3710]` |
| 3.3.3 | A capability MAY have an explanation, Requirements, a realization, Checks and child capabilities. All are optional. | `[D:3712]`, `[D:3719]` |
| 3.3.4 | A mechanism MUST have a name. | `[L:592]` |
| 3.3.5 | A mechanism MUST have Requirements, and it MAY have a realization and Checks, like a capability. | `[L:603]`, `[L:592]`, `[A]` |
| 3.3.6 | A pattern MUST have a name. | `[D:3799]` |
| 3.3.7 | Each part of a capability or a mechanism has one guard, listed in the table below. | `[D:3723]` |
| 3.3.8 | The model MUST consist of the capabilities, the mechanisms and the patterns of the project. | `[L:608]`, `[L:685]` |

| Part | Holds | Guarded by |
| --- | --- | --- |
| Requirements | product intent in a capability, engineering intent in a mechanism | the approval of a person |
| Realization | links, resources, mechanism lines, code lines, choices | the realization review |
| Checks | one or more Checks for each Scenario | the verification review, when one is declared |
| Explanation | an explanation | a staleness mark |

The guard of the Requirements of a mechanism is a fill-in. The others follow `[D:3725-3730]`.

### 3.4 Ids

| # | Rule | Source |
| --- | --- | --- |
| 3.4.1 | An id MUST be written by hand, in lowercase Latin letters, digits and hyphens. | `[D:3700]` |
| 3.4.2 | An id MUST NOT be derived from a title. A title is content and MAY change without changing identity. | `[D:3700]`, `[D:3702]` |
| 3.4.3 | A Requirement id MUST be unique in the whole project, capabilities and mechanisms together, and MUST NOT contain the path of its capability or mechanism. | `[D:3740]`, `[D:3746]`, `[A]` |
| 3.4.4 | A Check id MUST be unique in the project, whether its Scenario stands in a capability or in a mechanism. | `[D:3747]`, `[A]` |
| 3.4.5 | A Scenario id MUST be unique within its Requirement. A Scenario is identified by the pair of its Requirement id and its own id. | `[D:3742]`, `[D:3750]` |
| 3.4.6 | A mechanism name MUST be unique in the project. | `[A]` |
| 3.4.7 | See 3.4.3. | |
| 3.4.8 | A pattern name MUST be unique in the project. A pattern has no id. | `[D:3799]`, `[L:583]` |
| 3.4.9 | A component and an area MAY share a name. A name MUST resolve by the name and by the kind of element its position expects: an area, a component or a mechanism. | `[A]`, `[L:457]` |

### 3.5 Written form

| # | Rule | Source |
| --- | --- | --- |
| 3.5.1 | See 12.4.1. | |
| 3.5.2 | See 12.4.2. | |
| 3.5.3 | See 12.4.3. | |
| 3.5.4 | See 12.4.4. | |
| 3.5.5 | See 12.4.5. | |
| 3.5.6 | See 12.4.6. | |
| 3.5.7 | See 12.4.7. | |

---

## 4. Product intent

Status: Development.

Product intent is a Requirement that stands in a capability. It says what the system does for somebody outside it.

### 4.1 Requirement and Scenario

| # | Rule | Source |
| --- | --- | --- |
| 4.1.1 | A Requirement MUST state what must hold. | `[D:546]` |
| 4.1.2 | A Requirement of a capability and its Scenarios MUST speak about the system as somebody outside it meets it. | `[D:568]`, `[L:682]` |
| 4.1.3 | A Requirement MUST NOT be cut by component. | `[D:564]` |
| 4.1.4 | A Requirement MAY name a component boundary only when the promise is made at that boundary to somebody outside it. | `[D:569]` |
| 4.1.5 | A Scenario MUST be one concrete case of its Requirement. | `[D:549]` |
| 4.1.6 | A Scenario MUST belong to exactly one Requirement. | `[D:3750]` |
| 4.1.7 | A Requirement MAY have several Checks at several doors for one Scenario. | `[D:570]` |

### 4.2 The value rule

| # | Rule | Source |
| --- | --- | --- |
| 4.2.1 | A value MUST stand in the intent only when somebody outside the system relies on it. | `[D:573]`, `[L:762]` |
| 4.2.2 | A value that the team may change without breaking anybody MUST stay in configuration, and the Requirement MUST name it without the number. | `[D:573]` |
| 4.2.3 | Where a value stands in the intent, a Check MUST show that it holds. | `[D:573]`, `[L:762]` |

### 4.3 Context

| # | Rule | Source |
| --- | --- | --- |
| 4.3.1 | A Requirement or a Scenario MAY carry conditions, each stating one key and one exact value. | `[D:552]`, `[D:556]` |
| 4.3.2 | A Scenario takes the conditions of its Requirement and MAY add its own. | `[D:554]` |
| 4.3.3 | A Scenario that gives an inherited key another value is a finding of lint. | `[D:554]` |
| 4.3.4 | A Check states no condition of its own. | `[D:552]` |

### 4.4 Declarations and approval

| # | Rule | Source |
| --- | --- | --- |
| 4.4.1 | The intent of a capability consists of its terms and its Requirements. | `[D:3715]` |
| 4.4.2 | A Requirement MAY be put under evidence declarations: required Checks, a required realization review and a required verification review (see 9.4). | `[D:217]`, `[L:775]` |
| 4.4.3 | A Requirement under no review declaration has no review owed. Its status then reads "not reviewed". | `[D:3734]` |
| 4.4.4 | A Requirement under a realization review declaration MUST have an entry in the realization of its capability or mechanism. | `[D:3728]`, `[L:775]` |
| 4.4.5 | The Requirements of a capability MUST be guarded by the approval of a person. | `[D:3727]` |
| 4.4.6 | A Requirement MUST NOT contain a Check. Checks are kept apart from the Requirement. | `[D:3732]` |

---

## 5. Engineering intent

Status: Development.

Engineering intent is a Requirement that stands in a mechanism. It says what code keeps for the components of the system.

### 5.1 Whom a Requirement speaks for

| # | Rule | Source |
| --- | --- | --- |
| 5.1.1 | The two places of a Requirement MUST be called product intent and engineering intent. | `[L:571]`, `[L:682]` |
| 5.1.2 | Product intent and engineering intent name where a Requirement stands. They are not two kinds of element. A Requirement speaks about the intent it stands in, whichever it is. | `[L:682]` |
| 5.1.3 | A capability and a mechanism have the same parts: Requirements, a realization and Checks. | `[L:678]` |
| 5.1.4 | Every Requirement MUST be proven by Checks under its Scenarios, in a capability and in a mechanism alike. | `[L:678]` |
| 5.1.5 | (removed) | See 5.1.2. |
| 5.1.6 | A Requirement in a capability speaks for somebody outside the system, as they meet it. | `[P:678]`, `[L:682]` |
| 5.1.7 | A Requirement in a mechanism speaks for the components of the system, or for other intent that names the mechanism. | `[L:637]`, `[L:682]` |
| 5.1.8 | Operators, marketing and sales are roles of product intent. | `[L:635]` |
| 5.1.9 | A Requirement in a mechanism and its Scenarios MAY name any component, area or resource of the system. | `[P:627]` |
| 5.1.10 | Every part of the Requirement machinery applies to the Requirements of a mechanism with no restatement: conditions, patterns and fillings, declared reviews, status, ids and lint. | `[L:678]` |

| | Product intent | Engineering intent |
| --- | --- | --- |
| Element | Requirement | Requirement |
| Stands in | a capability | a mechanism |
| Speaks for | somebody outside the system | components of the system, or other intent that names the mechanism |
| Backed by | realization, Checks | realization, Checks |

### 5.2 Mechanism

| # | Rule | Source |
| --- | --- | --- |
| 5.2.1 | A Requirement is product intent or engineering intent by whether it stands in a capability or in a mechanism. | `[L:603]`, `[L:592]`, `[P:678]` |
| 5.2.2 | A mechanism MUST hold Requirements with Scenarios under them, exactly like a capability. | `[L:678]`, `[L:592]` |
| 5.2.3 | A mechanism MUST state its purpose in prose. | `[L:592]` |
| 5.2.4 | Each promise of a mechanism MUST be a Requirement. | `[L:678]` |
| 5.2.5 | See 7.2.10. | |
| 5.2.6 | A mechanism SHOULD exist only for a promise worth its own evidence. | `[L:622]` |
| 5.2.7 | A mechanism MAY be relied on by many Requirements and by other mechanisms. Using one MUST be a mechanism line, with a choice where needed, in the realization of the user. | `[L:594]`, `[L:592]`, `[L:622]`, `[L:736]` |
| 5.2.8 | A mechanism names the units, resources and settings of one project. It MUST NOT be written to be reused unchanged in another project. | `[P:539]` |
| 5.2.9 | The Requirements of a mechanism MUST be guarded by the approval of a person. | `[L:603]`, `[A]` |
| 5.2.10 | A mechanism MUST NOT be made per service only to prove wiring. The wiring is guarded by the realization review and, where wanted, by an enforced structure rule. | `[L:622]` |
| 5.2.11 | A mechanism MAY be kept by units of code or configuration wherever they live, including infrastructure code and housekeeping scripts. | `[P:625]` |
| 5.2.12 | A mechanism MAY state the metric it produces as a resource in its realization. It MAY state the metric as a Requirement when an alert depends on the metric's exact meaning. | `[L:637]` |

---

## 6. Realization

Status: Development.

Realization says how the intent is built in this project. The realization serves a capability and a mechanism alike. It holds the current choices of how, and the names that tie intent to components and code.

### 6.1 Entries

| # | Rule | Source |
| --- | --- | --- |
| 6.1.1 | The realization of a capability MUST have one entry for each Requirement that needs one. | `[D:612]`, `[D:3728]` |
| 6.1.2 | The realization of a mechanism MUST have a shared part. After it MAY come an entry per Requirement, naming only what that Requirement and its Scenarios mention. | `[L:592]`, `[P:663]` |
| 6.1.3 | An entry MAY hold links, resources, mechanism lines and choices with their reasons, and nothing else. An entry of a Requirement MUST NOT hold code lines (see 6.1.4). | `[L:427]`, `[L:594]`, `[L:595]`, `[L:736]` |
| 6.1.4 | The shared part of a mechanism's realization MAY hold code lines (see 6.5), and also mechanism lines and choices. An entry of a Requirement MUST NOT hold them. | `[L:592]`, `[L:662]`, `[A]`, `[L:736]` |
| 6.1.5 | See 6.1.3. | |

### 6.2 Links

| # | Rule | Source |
| --- | --- | --- |
| 6.2.1 | A link MUST have a kind, an address, a from end and a to end. | `[L:413]`, `[A]` |
| 6.2.2 | The from end and the to end MUST each name a component. A component side MAY qualify the name. Links end at components. | `[L:415]`, `[L:644]` |
| 6.2.3 | A link MUST be stated the same way whether or not the area has a structure profile. | `[L:413]` |
| 6.2.4 | The kinds of link that Azimuth knows are route, path, setting key and message. A table is a resource kind and not a link kind. | `[L:315]`, `[A]` |
| 6.2.5 | A structure profile MAY publish further link kinds. | `[L:427]` |
| 6.2.6 | An outside party MAY be an end of a link. | `[L:427]` |
| 6.2.7 | Where a structure profile reads the area, lint MUST hold each link against the graph the profile builds. | `[L:413]` |
| 6.2.8 | Where no structure profile reads the area, the realization review MUST judge each link. | `[L:413]` |
| 6.2.9 | A Requirement and a mechanism MAY name no links. No links is a normal state. | `[L:647]` |
| 6.2.10 | A structure profile finds how its stack writes links in code. The core knows only what a link holds and the link kinds. A link that a structure profile cannot match MUST be a finding or MUST be left to the reviewer. | `[L:672]` |

### 6.3 Resources

| # | Rule | Source |
| --- | --- | --- |
| 6.3.1 | A resource MUST be a named thing that exists apart from the code that uses it. | `[L:421]` |
| 6.3.2 | A code unit MUST NOT be named as a resource. | `[L:421]` |
| 6.3.3 | A resource MUST NOT be limited to infrastructure. A table, a queue, a flag, a content folder and a cluster object are resources. | `[L:420]`, `[L:421]` |
| 6.3.4 | A resource MUST have a kind, a name and an area. | `[L:432]`, `[L:644]`, `[A]` |
| 6.3.5 | Every resource MUST name its area. | `[L:432]` |
| 6.3.6 | A resource MAY name a path relative to its area, and MUST do so only where the path is part of the resource's identity. | `[L:432]` |
| 6.3.7 | A Requirement measured over time MAY name its objective as a resource. | `[L:423]` |
| 6.3.8 | A resource SHOULD be named only when a promise depends on who else touches it. Naming one makes the realization review stale when a unit starts to use it. It has no effect on which Checks are owed. | `[L:674]` |
| 6.3.9 | A manifest is a unit. A cluster object is a resource only when something relies on its name. | `[L:675]` |

### 6.4 Mechanism lines

| # | Rule | Source |
| --- | --- | --- |
| 6.4.1 | A mechanism line MUST name a mechanism of the project. | `[L:594]` |
| 6.4.2 | A mechanism line MAY stand in the entry of a Requirement and in the realization of a mechanism. Lines in sequence make a chain. | `[L:594]`, `[L:592]` |
| 6.4.3 | A mechanism line MUST have no effect on the status of the Requirement that holds it. | `[L:594]` |
| 6.4.4 | The mechanism lines of a project MUST NOT form a cycle. | `[L:594]` |
| 6.4.5 | Where a structure profile exists, lint MUST hold each mechanism line against the graph. | `[L:594]` |

### 6.5 Code lines

| # | Rule | Source |
| --- | --- | --- |
| 6.5.1 | The shared part of a mechanism's realization names its code with four code lines, read as boundaries: a file line names one path in an area, a folder line names a path prefix in an area, a unit line names one unit that a structure profile derives, at any grain, and a kind line names every unit of a kind in an area. | `[L:661]`, `[L:662]` |
| 6.5.2 | A file line or a folder line MUST name its area and a path counted from the mount of that area that holds the file. A path found under two mounts of one area MUST be a finding of lint. A kind line MUST name a kind and an area. | `[D:2438]`, `[D:3127]`, `[L:716]`, `[A]` |
| 6.5.3 | A mechanism SHOULD name each unit that keeps one of its Requirements, including configuration files of external components. | `[A]` |
| 6.5.4 | Replacing file lines and folder lines with unit lines on adopting a structure profile MAY be done. It is not required. | `[L:662]` |
| 6.5.5 | A structure rule about grain, such as one type per file, belongs to each structure profile per kind. The core MUST NOT state it. | `[L:654]`, `[L:655]` |
| 6.5.6 | Digests stay at file grain. | `[D:1072]` |
| 6.5.7 | Where a structure profile reads the area, each code line SHOULD resolve to the profile's units for the graph and for lint of mechanism lines. | `[P:658]` |

### 6.6 Choices

| # | Rule | Source |
| --- | --- | --- |
| 6.6.1 | A choice MUST be prose. A choice says how the team built something and why. It can change without anyone approving the intent again. | `[P:573]`, `[L:736]` |
| 6.6.2 | A choice MUST carry its reason. | `[P:573]`, `[D:3250]`, `[L:736]` |
| 6.6.3 | A choice has no type, no name and no id. | `[P:573]`, `[L:736]` |
| 6.6.4 | A choice MUST state why and MUST NOT state only what. | `[D:3252]`, `[L:736]` |
| 6.6.5 | A choice earns its place only if a capable agent that reads the intent and the code would get it wrong or undo it. | `[D:3252]`, `[L:736]` |
| 6.6.6 | A choice MUST NOT carry a Check. A choice that needs a test MUST be rewritten as a Requirement of a mechanism. | `[L:593]`, `[L:678]`, `[L:736]` |
| 6.6.7 | The realization review judges the choices. | `[L:593]`, `[D:3194]`, `[L:736]` |

### 6.7 What the realization is, and what it never holds

| # | Rule | Source |
| --- | --- | --- |
| 6.7.1 | The realization MUST be the current set of choices, links, resources, mechanism lines and code lines. | `[L:595]`, `[L:736]` |
| 6.7.2 | The history of a choice MUST be kept in archived plans, decision notes and git, and MUST NOT be kept in the realization. | `[L:595]`, `[L:736]` |
| 6.7.3 | The realization MUST NOT hold domain entities, API contracts or database schemas. They belong to the plan of a change. | `[L:514]` |
| 6.7.4 | The realization MUST NOT hold a walk through the code or behavior already said in a Scenario. | `[D:3254]`, `[D:3257]` |
| 6.7.5 | The realization SHOULD be written with the code, once the code works. | `[D:3262]` |
| 6.7.6 | There is no design element. The promises of a design become a pattern that a Requirement of a mechanism uses. The choices of a design are material that a package hands to an agent at adoption, written into the mechanism's realization in the project's own names. | `[L:687]`, `[L:736]` |

---

## 7. Verification

Status: Development.

Verification says how each Scenario is shown to hold. It lives in Checks and in the tests the Checks name.

### 7.1 The Check

| # | Rule | Source |
| --- | --- | --- |
| 7.1.1 | A Check MUST state one claim. | `[D:699]` |
| 7.1.2 | A Check MUST stand under a Scenario. It MUST NOT stand under anything else. | `[L:593]`, `[L:678]` |
| 7.1.3 | A Check MUST have an id, a claim and a suite. It MAY have a reuse limit. | `[D:709]`, `[D:715-719]` |
| 7.1.4 | A Check MUST name exactly one suite, and the suite MUST be declared in the project file. | `[D:705]`, `[D:901]` |
| 7.1.5 | A Check MUST belong to one Scenario of one Requirement, in a capability and in a mechanism alike. | `[D:3750]`, `[L:678]` |
| 7.1.6 | The verification of a Scenario MUST hold nothing but Checks. | `[D:3721]` |
| 7.1.7 | The claim MUST say, in this order, through which door the tests look, what each part shows, and what is not shown. | `[D:832]` |
| 7.1.8 | A Check of a mechanism is an ordinary Check. | `[L:564]` |
| 7.1.9 | Deferring a failed Check MUST NOT be defined by the core. It is left to the server. | `[L:564]` |

### 7.2 Tests and markers

| # | Rule | Source |
| --- | --- | --- |
| 7.2.1 | A marker enrolls a test in exactly one Check. It names the Check id. | `[D:723]`, `[D:3284]` |
| 7.2.2 | The suite's declaration MUST name its marker form. | `[D:736]` |
| 7.2.3 | A test with no marker MUST NOT count as evidence. | `[D:807]` |
| 7.2.4 | A marker on code that is not a test MUST be a finding. | `[D:725]` |
| 7.2.5 | A Check passes only when every enrolled test ran and passed. | `[D:699]` |
| 7.2.6 | If any enrolled test failed, the Check MUST fail. | `[D:879]` |
| 7.2.7 | If no test failed and any enrolled test was inconclusive, skipped or not run, the Check MUST have no result. | `[D:880]` |
| 7.2.8 | If every enrolled test ran and passed, the Check MUST pass. | `[D:881]` |
| 7.2.9 | A package MAY make passing stricter and MUST NOT make it looser. | `[D:885]` |
| 7.2.10 | A Requirement proven by reading files MUST get an ordinary Check in a suite of whichever tool tests those files, such as helm-unittest or kyverno test. The command adapter is the fallback for a tool with no adapter yet. Enforcement MUST NOT take the place of such a Check. | `[L:640]` |

### 7.3 The door rule

| # | Rule | Source |
| --- | --- | --- |
| 7.3.1 | A Check MAY be made of parts: a test through a door of the system, and tests of one part in isolation. | `[D:828]` |
| 7.3.2 | A Check under a Scenario of a capability MUST NOT be made only of tests of one part in isolation. | `[D:830]` |
| 7.3.3 | The test through a door MUST be present once for each place where the part is wired. | `[D:831]` |
| 7.3.4 | The parts of a Check are one Check and not several. One failed test fails the Check. | `[D:828]`, `[D:833]` |
| 7.3.5 | A Check under a Scenario of a mechanism's Requirement MAY be made only of tests of the mechanism in isolation. The verification review judges each such Check like any other. | `[P:538]` |
| 7.3.6 | The claim of a Check made only of isolated tests MUST say what its tests do not show, including that other instances or other wiring are not tested. | `[D:832]`, `[A]` |
| 7.3.7 | A journey MAY be a part of several Checks. The claim of each Check that relies on it MUST name the stretch of the journey it relies on. | `[D:840]`, `[D:844]` |
| 7.3.8 | One failed journey MUST fail every Check that it is a part of. | `[D:845]` |

### 7.4 Reuse

| # | Rule | Source |
| --- | --- | --- |
| 7.4.1 | A result MUST be reused by default, while its evidence is current. | `[D:927]` |
| 7.4.2 | A Check MAY declare that its result is never reused, with a reason. | `[D:929]`, `[D:933]` |
| 7.4.3 | A result of a Check that is never reused MUST be bound to its run. | `[D:951]` |

### 7.5 Examples

The examples of the files that hold Checks are in section 12.

### 7.6 The general picture

Status: Informative. This subsection states no rules. It rests on `[L:701]`, `[L:710]`, `[L:712]` and `[L:714]`.

Two structures cross the project.

The intent structure says what the system does. Capabilities say what users see the system do. Mechanisms say what the system does inside, where users do not see it. Patterns hold intent written once and used by many Requirements.

The ownership structure says who is responsible for which code. Repositories hold areas. A person lists the folders and files of each area in the declaration of its repository (see 12.3.2). Tools find the classes and methods inside them. Components are what runs, and each is built from areas.

Neither structure follows the other (3.3.2). One Requirement can reach several areas.

The matrix below puts Requirements in rows and areas in columns. A cell says how that Requirement reaches that area.

| Requirement / area | `website` | `payouts-api` | `payouts-db` | `payouts-cache` |
| --- | --- | --- | --- | --- |
| `payout-summary-is-fresh` (capability) | `Link: route GET /payouts/summary, website (server) to payouts-api` | the other end of the same link; the suite `api` of its Checks lives here | `Resource: table payouts, in payouts-db` | `Resource: keyspace payout-summary, in payouts-cache` |
| `one-load-per-key` (mechanism `shared-cache`) | | `File: src/Caching/CachedReader.cs, in payouts-api`; the suite `api` of its Check lives here | `Resource: table payouts, in payouts-db` | `File: payouts-cache.conf, in payouts-cache` |

The matrix shows four things.

- The cells are realization. links, resources and code lines are the only things that connect a row to a column (6.1.3, 6.5.1). An empty cell is normal (6.2.9).
- Evidence crosses the matrix too. A Check stands under a Scenario, which belongs to a row (7.1.2). The Check belongs to a suite, which belongs to an area, which is a column (7.1.4, 3.1.5).
- Each structure changes on its own. Moving a file inside its area changes no Requirement (3.3.2). Rewording a Scenario changes no area.
- Structure profiles make the columns finer. A profile finds the classes and methods inside an area, and it resolves a cell down to them (10.3.2, 6.5.1).

---

## 8. Origins

Status: Development.

An origin is the record that a pattern use or a form instance leaves on the Scenarios it produces. The core knows origins as the one record that assembly and staleness read. This section defines origins and the pattern.

### 8.1 Origins and forms

| # | Rule | Source |
| --- | --- | --- |
| 8.1.1 | The core MUST know origins and how origins nest. | `[L:347]`, `[L:688]` |
| 8.1.2 | A form is a kind of writing that expands into Scenarios, such as a state model or a decision table. A package MAY define forms. | `[L:688]`, `[L:347]` |
| 8.1.3 | Each written instance of a form MUST leave an origin on each Scenario it produces. | `[L:688]`, `[L:347]` |
| 8.1.4 | Each use of a pattern MUST leave an origin on each Scenario it produces. | `[L:688]` |
| 8.1.5 | An origin MAY stand inside another origin. | `[L:347]` |
| 8.1.6 | Every origin MUST follow these limits: it is additive only, terms are followed and not replaced, nothing assembled is written to the tree, and it holds no logic. | `[P:580]` |
| 8.1.7 | How a kind of form is defined is not specified by this draft. The matter is reserved. | `[L:583]` |

### 8.2 The pattern

| # | Rule | Source |
| --- | --- | --- |
| 8.2.1 | A pattern is a reusable definition of intent, used by reference: a use names the pattern and fills its terms. It is native to the Azimuth Specification and is not a form. Its definition MUST NOT hold a Requirement and MUST NOT carry an id. | `[L:688]`, `[L:583]` |
| 8.2.2 | See 12.2.5. | |
| 8.2.3 | See 12.7.1. | |
| 8.2.4 | A pattern MUST hold its terms, then the statement of the promise, then its Scenarios. | `[L:583]`, `[D:3803]` |
| 8.2.5 | A term MUST have a word and a definition. | `[D:3810]` |
| 8.2.6 | A term MUST be marked wherever the pattern's text uses it. The marked words MUST match a term exactly. | `[D:3812]` |
| 8.2.7 | A pattern MUST hold, for each Scenario, its claim as plain prose with no Check id and no suite. | `[D:3804]` |
| 8.2.8 | A pattern MUST NOT have a realization. | `[L:374]` |
| 8.2.9 | A pattern has no evidence of its own and MUST NOT be shown as proven. Its status is shown per use. | `[D:3795]`, `[D:3866]`, `[L:688]` |
| 8.2.10 | A pattern copied from elsewhere MUST be owned by the project from then on. It has no pin, no version and no update. | `[D:3897]` |
| 8.2.11 | A pattern MUST be approved once. | `[D:3879]`, `[L:688]` |
| 8.2.12 | A pattern serves Requirements in capabilities and in mechanisms alike. | `[L:688]`, `[L:687]` |

### 8.3 The use

| # | Rule | Source |
| --- | --- | --- |
| 8.3.1 | A use MUST be a Requirement that names a pattern. It MAY stand in a capability or in a mechanism. | `[D:3826]`, `[L:688]` |
| 8.3.2 | A use has its own Requirement id. | `[D:3826]`, `[D:3740]` |
| 8.3.3 | A use MUST give one filling for each term of its pattern: the term and what it is here. | `[D:3826]` |
| 8.3.4 | A use MAY add prose, declarations and Scenarios of its own. | `[D:3826]` |
| 8.3.5 | A use MUST NOT remove, replace or reword anything of the pattern. | `[D:3841]` |
| 8.3.6 | A filling for a term that the pattern does not have, and a term with no filling, MUST be findings of lint. | `[D:3881]`, `[A]` |
| 8.3.7 | Each Scenario that the pattern gives a use MUST get a Check of the use's own, with its own id and its own suite. | `[D:3843]` |
| 8.3.8 | A Check of a use with no prose takes the pattern's claim. A Check with prose claims its prose. | `[D:3843]` |
| 8.3.9 | A Scenario of a pattern, in a use, is identified by the pair of the use's id and the Scenario's id. | `[D:3750]` |

### 8.4 Assembly

| # | Rule | Source |
| --- | --- | --- |
| 8.4.1 | The core MUST assemble each use into one Requirement: the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks. | `[D:3862]` |
| 8.4.2 | Every command that reads intent MUST read the assembled Requirement. | `[D:3862]` |
| 8.4.3 | A term MUST be followed by its filling and MUST NOT be replaced by it. | `[D:3864]` |
| 8.4.4 | An assembled Requirement MUST NOT be written to the tree. | `[D:3862]` |
| 8.4.5 | A use MUST be read whole in the assembled view. The Checks of a use carry no mark of the pattern. | `[L:585]` |
| 8.4.6 | The assembly MUST NOT contain conditions, loops or computed values. | `[P:580]` |

The assembled form of `payout-summary-is-fresh` reads: "After data (a customer's payout summary) changes, every reader sees the change within freshness bound (one second), and no later read shows the older value." Then it carries the Scenario of the pattern, then the use's own Scenario.

### 8.5 Forms

| # | Rule | Source |
| --- | --- | --- |
| 8.5.1 | A form instance written in a Requirement, such as a state model or a decision table, MUST leave an origin on each Scenario it produces. | `[L:688]`, `[L:347]` |
| 8.5.2 | The kinds of form, their syntax and the way their rows give Scenarios their ids are not specified by this draft. | `[L:583]` |

---

## 9. Evidence kinds

Status: Development.

Evidence is what shows how far code meets its intent. This section names the kinds of evidence and says what each one shows.

### 9.1 The kinds

| # | Rule | Source |
| --- | --- | --- |
| 9.1.1 | Azimuth has three kinds of evidence: Checks, enforcement and reviews. | `[P:394]` |
| 9.1.2 | A Check shows that tests ran and passed for a claim about a Scenario. | `[D:699]` |
| 9.1.3 | Enforcement shows that a structure rule holds. | `[D:2558]` |
| 9.1.4 | A review shows what a person or an agent judged about intent, realization or verification. | `[D:3164]`, `[D:2990]` |
| 9.1.5 | A test MUST be anything an adapter can list, run and report on. A probe and a scan are tests. | `[D:793]`, `[L:796]` |

### 9.2 Enforcement

| # | Rule | Source |
| --- | --- | --- |
| 9.2.1 | A structure profile MAY define structure kinds, map each kind to a role, and state structure rules. | `[D:2558]` |
| 9.2.2 | A structure profile MUST be optional. | `[D:2554]`, `[L:412]` |
| 9.2.3 | The term "structure profile" MUST be written whole. | `[L:507]` |
| 9.2.4 | Each structure rule MUST be proven by an enforcer. | `[D:2558]` |
| 9.2.5 | An enforcer MUST be a command with a uniform report: pass or fail, items examined, and violations. | `[D:2581]` |
| 9.2.6 | A structure rule MAY be held at one of three levels: the compiler, a static enforcer, or a dynamic enforcer. A static enforcer is preferred where the structure rule can be seen in the code. | `[D:2573]`, `[D:2579]` |
| 9.2.7 | A package that ships an enforcer MUST ship examples that break each structure rule, and the enforcer MUST report every one. | `[D:2632]` |
| 9.2.8 | A structure profile MAY publish the component sides and the link kinds it knows. | `[L:417]`, `[L:427]` |

### 9.3 Reviews

| # | Rule | Source |
| --- | --- | --- |
| 9.3.1 | The realization review MUST judge whether the code follows each choice of the entry. | `[D:3194]`, `[L:736]` |
| 9.3.2 | The realization review MUST judge whether the code at the anchors of the entry does something that nothing in the intent asks for. | `[D:3195]` |
| 9.3.3 | The realization review SHOULD judge whether anything the entry needs lies outside its anchors. | `[D:3193]`, `[A]` |
| 9.3.4 | The verification review MUST judge whether the Checks of a Requirement, taken together, show it. | `[D:570]`, `[D:2990]` |
| 9.3.5 | A Requirement is put under a realization review or a verification review by an evidence declaration (see 9.4). | `[D:217]`, `[L:775]` |
| 9.3.6 | A Requirement of a mechanism is put under the same two reviews as any Requirement. | `[L:678]`, `[L:775]` |
| 9.3.7 | A review MUST record its outcome, its reviewer, the digest of each part it covered, and its issues. | `[D:3208]` |
| 9.3.8 | A review MUST NOT hold free notes. Something a later reader needs becomes a choice. | `[D:3215]`, `[L:736]` |
| 9.3.9 | The default reviewer SHOULD be an agent that did not write the code, in a fresh session. A person MAY always review. | `[D:3219]`, `[D:3242]` |
| 9.3.10 | See 10.5.2. | |
| 9.3.11 | The realization review judges the code. It MUST always ask four questions: whether the anchors are complete, whether the choices are followed, whether the code does anything the intent does not ask for, and whether the code does what each Scenario says. | `[L:779]`, `[D:3194]`, `[D:3195]` |
| 9.3.12 | The fourth question of 9.3.11 MUST be asked whether or not the Requirement has Checks. design.md asks it only without Checks (3196). | `[L:779]` |
| 9.3.13 | The verification review judges the Checks: whether together they show the Requirement, and what they miss. It reads the code to find that. | `[L:779]`, `[D:2990]` |
| 9.3.14 | Either review MAY read anything it needs. | `[L:779]` |
| 9.3.15 | A review MUST NOT make a Requirement proven. Only Checks do (see 11.1). | `[L:779]` |

### 9.4 Evidence declarations

| # | Rule | Source |
| --- | --- | --- |
| 9.4.1 | A Requirement MAY be put under three evidence declarations: checks, realization review and verification review. | `[L:775]`, `[L:777]` |
| 9.4.2 | `required` MUST be the only value of an evidence declaration in this draft. The list of values MAY grow. | `[L:777]` |
| 9.4.3 | With no declaration nothing is required. There is no value that opts out. | `[L:782]`, `[L:783]` |
| 9.4.4 | A declaration made for a capability MUST apply to every Requirement of that capability and of every capability nested under it. | `[L:775]` |
| 9.4.5 | A declaration below MUST NOT weaken a declaration above. A nested capability cannot turn one off. | `[L:775]` |
| 9.4.6 | Under a checks declaration, a Scenario with no Check MUST be a finding of lint. | `[L:771]`, `[L:773]` |
| 9.4.7 | A review that a declaration requires, and that has no current record, MUST be owed. | `[L:771]` |
| 9.4.8 | Under no checks declaration, a Scenario with no Check is a gap. It is not a finding of lint. | `[L:771]`, `[D:93]`, `[D:3950]` |
| 9.4.9 | A required review MAY carry a focus: prose that adds to the questions of the review and never replaces them. | `[L:767]`, `[L:769]` |
| 9.4.10 | The record of a review with a focus MUST say what the review found on the focus. | `[L:769]` |
| 9.4.11 | A declaration made for a mechanism MUST apply to every Requirement of that mechanism. Mechanisms do not nest, so it applies to nothing else. | `[L:784]` |

### 9.5 Adapters

| # | Rule | Source |
| --- | --- | --- |
| 9.5.1 | The command adapter MUST run every executable file in the folder of its suite that carries a marker. | `[D:801]`, `[L:790]`, `[L:796]` |
| 9.5.2 | One file is one test. | `[D:801]`, `[L:790]` |
| 9.5.3 | The marker of a file MUST be a comment line in the file, in the form that the suite declares. | `[D:769]`, `[D:801]` |
| 9.5.4 | The command adapter MUST take its result from the exit code alone: 0 is passed, 2 is not run, and any other code is failed. | `[L:789]`, `[L:793]`, `[L:796]` |
| 9.5.5 | What a file printed MUST be the reason of a result of not run. | `[L:793]`, `[L:796]` |
| 9.5.6 | An adapter MUST report the first attempt of each test and MUST NOT retry. | `[D:2751]` |
| 9.5.7 | Reporting the context that its components applied MUST be an optional capability of every adapter. | `[L:793]`, `[L:795]`, `[D:1289]` |
| 9.5.8 | Where an adapter does not report it, a Check whose Scenario carries a condition MUST be owed with the reason "context not applied". A Check with no condition MUST NOT be affected. | `[L:793]`, `[L:795]`, `[D:2787]`, `[D:2921]` |
| 9.5.9 | The command adapter MUST have the capability of 9.5.7 for files that start the components they test. | `[L:795]`, `[L:796]` |

The rules on the conditions of a Scenario are in 4.3. 9.5.8 completes them.

---

## 10. Evidence validity

Status: Development.

This section is the one rule that says when a piece of evidence still stands. Every kind of evidence names its parts. Evidence stands while the digest of each part is the same.

### 10.1 The rule

| # | Rule | Source |
| --- | --- | --- |
| 10.1.1 | Every kind of evidence MUST declare the parts its evidence depends on. | `[P:596]` |
| 10.1.2 | The digest of a part MUST be computed from content alone. | `[P:596]`, `[D:1068]` |
| 10.1.3 | Every digest MUST name the scheme that produced it, and two digests of different schemes MUST NOT be equal. | `[D:1109]`, `[D:1120]` |
| 10.1.4 | Each piece of evidence MUST record the digest of each of its parts when it is produced. | `[D:1030]` |
| 10.1.5 | A piece of evidence is current if and only if each recorded digest equals the present digest of the same part. | `[P:596]` |
| 10.1.6 | When evidence is not current, an implementation MUST name each part whose digest differs. | `[D:1024]`, `[D:3158]` |
| 10.1.7 | Equal digests MUST make evidence current on any branch and after any revert. Validity follows content, not commits. | `[D:989]`, `[D:3158]` |
| 10.1.8 | A Check with no current pass is owed. A review or an approval that is not current is stale. | `[D:996]`, `[D:3150]` |
| 10.1.9 | The digest of a file MUST be the object id git gives it. | `[D:1072]` |

### 10.2 Parts made of text

| # | Rule | Source |
| --- | --- | --- |
| 10.2.1 | A part made of intent MUST be digested over its assembled text. | `[P:596]` |
| 10.2.2 | Model text MUST be normalized before it is digested: Unicode form NFC, every line ending LF, spaces and tabs removed from line ends, and nothing else changed. | `[D:1107]` |
| 10.2.3 | An approval MUST depend only on the text a person approved. For a definition that is its own text. For a use it is its fillings and its own text. | `[P:596]` |
| 10.2.4 | A change to a pattern MUST make the approval of that pattern owed. It MUST NOT by itself make the approval of a use owed. | `[D:3879]`, `[P:596]` |
| 10.2.5 | A Check of a use with no prose of its own has the pattern's claim as its claim part, with each marked term followed by the use's filling. A Check with prose has its prose alone. | `[D:3883]` |
| 10.2.6 | A changed claim of a pattern MUST owe the Checks that take it in every use. A changed filling MUST owe the Checks of that use whose claim marks the term. | `[D:3876]`, `[D:3883]` |
| 10.2.7 | A term added, renamed or removed in a pattern MUST be a finding of lint in every use until each use is brought in line. | `[D:3881]` |
| 10.2.8 | An approval MUST cover the written text of section 12, and 10.2.1 to 10.2.7 stay tied to that written text. A form that an implementation keeps internally or prints MUST NOT take the place of the text that was approved. | `[L:753]` |

### 10.3 Parts made of code

| # | Rule | Source |
| --- | --- | --- |
| 10.3.1 | Where no structure profile reads the area, a code part MUST include every file of the repository. | `[D:1037]`, `[D:1018]` |
| 10.3.2 | Where a structure profile reads the area, an implementation MAY narrow a code part to the units the profile derives. | `[D:1016]`, `[P:596]` |
| 10.3.3 | A narrowed code part MUST include every file whose change could alter what the evidence shows. | `[P:596]` |
| 10.3.4 | Where the provider cannot tell whether a file matters, the part MUST include the file. | `[D:1188]`, `[P:596]` |
| 10.3.5 | A file that git ignores MUST NOT be part of any code part. | `[D:1066]` |

### 10.4 Chains

| # | Rule | Source |
| --- | --- | --- |
| 10.4.1 | A mechanism line MUST be part of the realization entry that holds it. | `[P:596]` |
| 10.4.2 | The content of a mechanism that a Requirement names MUST NOT be a part of any evidence of the naming Requirement. | `[P:596]` |
| 10.4.3 | The code of a named mechanism MAY be a part of the code part of a Check, when the tests of the Check reach it. | `[P:596]` |
| 10.4.4 | A change inside a mechanism MUST NOT make evidence of the Requirements that name it not current, except through a part that the evidence has in its own right. | `[P:596]`, `[L:594]` |

### 10.5 The parts of each kind of evidence

| # | Rule | Source |
| --- | --- | --- |
| 10.5.1 | The parts of each kind of evidence MUST be those in the table below. | `[P:596]` |
| 10.5.2 | A project MAY declare a further kind of review. Its parts MUST be chosen from the parts in the table. | `[P:596]` |

| Kind of evidence | Parts | Source |
| --- | --- | --- |
| Check result | the claim, assembled; the marked tests; the code the tests reach; the environment; the method | `[P:596]`, `[D:1026]` |
| Approval | the approved text | `[P:596]` |
| Realization review | the Requirement, assembled; its realization entry; the code at its anchors | `[P:596]`, `[D:3152]` |
| Verification review | the claims; the marked test files; the measuring code | `[P:596]`, `[D:2992]` |
| Enforcement result | the structure rule; the units it ranges over | `[P:596]` |

| Part | What it holds | Source |
| --- | --- | --- |
| Claim | the claim text followed by its effective condition, normalized | `[D:1131]` |
| Tests | the files of the marked tests | `[D:1026]` |
| Code reached | the code part, defined by 10.3 | `[P:596]` |
| Environment | the name of the environment in which the tests ran | `[D:1127]` |
| Method | how the evidence was measured: the schemes, the providers, the structure profile | `[D:1028]` |
| Realization entry | the lines and choices of the entry, including its mechanism lines | `[P:596]` |
| Anchors | the units that the code lines of a mechanism name, or for a Requirement of a capability, the code that a link or a resource line resolves to | `[A]` |
| Measuring code | the code that decides what a test observes | `[D:652]`, `[D:2995]` |

The definition of an anchor is a fill-in. It replaces the roots of `design.md`, which this draft does not carry.

### 10.6 Informative cases

| What changes | What becomes not current |
| --- | --- |
| The text of a Scenario of `payout-summary-is-fresh` | its approval, its realization review and its verification review. No Check is owed, because a Scenario's text is not part of a Check's fingerprint `[D:3877]` |
| A filling of the use | the approval of the use, and each Check of the use whose claim marks that term `[D:3883]` |
| A claim of the pattern `bounded-staleness` | the Checks that take it, in every use, and the verification review of every use `[D:3876]` |
| A term of the pattern `bounded-staleness` added, renamed or removed | the approval of the pattern, and a lint finding in every use until each is brought in line `[D:3879]`, `[D:3881]` |
| A line or a choice of the realization of `shared-cache` | The realization review of the Requirements of `shared-cache`. Not that of `payout-summary-is-fresh` |
| A file the tests of `hot-key-loads-once` reach | the Check `hot-key-loads-once` |
| A unit starts to use the keyspace `payout-summary` | The realization review of `payout-summary-is-fresh`. No Check is owed `[L:674]` |
| A file in `website` while no structure profile reads it | every Check whose code part is the whole repository |

---

## 11. Status

Status: Development.

Status belongs to Requirements. It is what an implementation says about a Requirement, from the evidence it holds. Status says what evidence exists and whether it is current. It does not say that the code is correct.

| # | Rule | Source |
| --- | --- | --- |
| 11.1 | A Requirement is proven when each of its Scenarios has a Check, each of those Checks has a current pass, and every review required of it is recorded and current. | `[D:30]`, `[L:775]` |
| 11.2 | A Requirement that is not proven is incomplete. | `[D:2194]` |
| 11.3 | The word "proven" MUST name a status. It MUST NOT be used as a claim that the code is correct. | `[D:30]` |
| 11.4 | A mechanism has no status of its own. Its Requirements have the status. | `[L:678]`, `[A]` |
| 11.5 | A pattern MUST NOT be shown as proven. Its uses are shown with their own status. | `[D:3866]` |
| 11.6 | The status of a Requirement MUST be independent of the mechanisms it names with `Mechanism:` lines. | `[L:594]` |
| 11.7 | The status of a Requirement of a mechanism MUST be independent of the mechanisms that its realization names with mechanism lines. | `[P:575]` |
| 11.8 | The state of one Check MUST be one of passed, failed or owed. A passed Check is shown as run now or as kept. | `[D:3003]` |
| 11.9 | An owed Check MUST state its reason: an input changed, never run, deferred by the lane, cannot run here, failed on these inputs, inconclusive, contradicted, the start-up guard is owed, expired, no result, context not applied, or runs in CI. | `[D:3012]` |
| 11.10 | The state of a review MUST be one of not reviewed or owed. An owed review MUST state its reason. | `[D:2196]` |
| 11.11 | Where no approval is recorded, status MUST say "approval: not recorded". | `[D:2197]` |
| 11.12 | A Requirement or a Scenario whose `Context:` condition is false in a deployment is "Not applicable here". No evidence is owed for it there. | `[D:2313]` |
| 11.13 | A mark that weakens a pass MUST be shown next to the pass and MUST NOT be hidden. | `[D:3018]` |
| 11.14 | A Scenario with no Check at all MUST be shown as having no Check. | `[D:3023]` |

---

## 12. The written form

Status: Development.

The written form says how the data model of sections 2 to 11 is written in files: the folder layout, the file names, the headings, the declaration lines and the TOML files.

### 12.1 What the written form is

| # | Rule | Source |
| --- | --- | --- |
| 12.1.1 | Markdown files and the TOML files of this section MUST be the only written form of the model in a repository. | `[L:753]` |
| 12.1.2 | An implementation MAY keep any other form of the model internally, such as a store or a cache. | `[L:753]` |
| 12.1.3 | An implementation MAY print the model in other formats. | `[L:753]` |
| 12.1.4 | An approval covers the written text, and not the data model alone (see 10.2.8). | `[L:753]` |
| 12.1.5 | The rules of sections 2 to 11 speak in data-model terms. They apply to every form of the model, kept or printed. | `[L:753]` |

### 12.2 Folders and files

| # | Rule | Source |
| --- | --- | --- |
| 12.2.1 | A capability MUST be a folder under `azimuth/capabilities/`, at any depth. | `[D:3710]`, `[D:1784]`, `[L:685]` |
| 12.2.2 | A capability folder MAY hold `README.md`, `intent.md`, `realization.md`, `verification.md` and child capabilities. All are optional. | `[D:3712]`, `[D:3719]`, `[L:762]` |
| 12.2.3 | A mechanism MUST be a folder `azimuth/mechanisms/<name>/`. | `[L:592]` |
| 12.2.4 | A mechanism folder MUST hold `intent.md`, and it MAY hold `realization.md` and `verification.md`, like a capability. | `[L:603]`, `[L:592]`, `[A]`, `[L:762]` |
| 12.2.5 | A pattern MUST be a folder `azimuth/patterns/<name>/`. | `[D:3799]` |
| 12.2.6 | The model is three sibling folders: `azimuth/capabilities/`, `azimuth/mechanisms/` and `azimuth/patterns/`. | `[L:608]`, `[L:685]` |
| 12.2.7 | A pattern folder MUST hold `intent.md` and `verification.md`, and MUST NOT hold `realization.md`. | `[D:3799]`, `[D:3804]`, `[L:374]`, `[L:762]` |
| 12.2.8 | Each file of a capability or a mechanism holds the part of the data model listed in the table below. | `[D:3723]` |

| File | Holds | Guarded by |
| --- | --- | --- |
| `intent.md` | Requirements: product intent in a capability, engineering intent in a mechanism | the approval of a person |
| `realization.md` | links, resources, mechanism lines, code lines, choices | the realization review |
| `verification.md` | Checks | the verification review, when one is declared |
| `README.md` | an explanation | a staleness mark |

The two places of a Requirement are told apart by folder, `azimuth/capabilities/` or `azimuth/mechanisms/`, and not by file name.

### 12.3 The TOML files

| # | Rule | Source |
| --- | --- | --- |
| 12.3.1 | The model repository MUST hold the project file `azimuth/project.toml`, and no other repository holds one. It declares the repositories, the areas and the components of the project, and the suites. | `[D:1832]` |
| 12.3.2 | Every repository MUST hold `azimuth/repository.toml`. It states the repository's own name, the name of the model repository, and the mounts of the repository's areas. | `[D:1787]` |
| 12.3.3 | A component MAY declare sides with the optional key `sides` on its `[[component]]` entry. | `[L:416]` |
| 12.3.4 | A suite MUST be declared in the project file. | `[D:705]`, `[D:901]` |

A project of the running example has this project file and, in the model repository, this repository file.

```toml
# azimuth/project.toml

[[repository]]
name = "payouts"
target = "main"

[[area]]
name = "payouts-api"
repository = "payouts"

[[area]]
name = "payouts-worker"
repository = "payouts"

[[area]]
name = "website"
repository = "payouts"

[[area]]
name = "payouts-db"
repository = "payouts"

[[area]]
name = "payouts-mq"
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
name = "payouts-worker"
areas = ["payouts-worker"]

[[component]]
name = "website"
areas = ["website"]
sides = ["browser", "server"]

[[component]]
name = "postgres"
areas = ["payouts-db"]

[[component]]
name = "rabbitmq"
areas = ["payouts-mq"]

[[component]]
name = "redis"
areas = ["payouts-cache"]

[[component]]
name = "bank"
areas = ["bank"]
```

```toml
# azimuth/repository.toml

name = "payouts"
model_repository = "payouts"

[[area]]
name = "payouts-api"
mounts = ["payouts-api", "azimuth"]

[[area]]
name = "payouts-worker"
mounts = ["payouts-worker"]

[[area]]
name = "website"
mounts = ["website"]

[[area]]
name = "payouts-db"
mounts = ["deploy/postgres"]

[[area]]
name = "payouts-mq"
mounts = ["deploy/broker"]

[[area]]
name = "payouts-cache"
mounts = ["deploy/redis"]

[[area]]
name = "bank"
mounts = []
```

`postgres`, `rabbitmq`, `redis` and `bank` are external components. Their areas are `payouts-db`, `payouts-mq`, `payouts-cache` and `bank`. The bank has an area with no files, because the project builds none of it.

### 12.4 Headings and declarations

| # | Rule | Source |
| --- | --- | --- |
| 12.4.1 | A structure heading MUST hold a structure word, a colon and an id, as in `## Requirement: payout-summary-is-fresh`. | `[D:608]` |
| 12.4.2 | The reader MUST read the structure word and MUST NOT depend on the heading level. | `[D:613]` |
| 12.4.3 | The text under a heading is free prose in any language. It MUST NOT be required to have a fixed shape such as Given, When, Then. | `[D:609]`, `[D:610]` |
| 12.4.4 | A line that starts with a declaration word and a colon is a declaration, wherever it stands under its heading. | `[D:611]` |
| 12.4.5 | The declaration words are `Context`, `Checks`, `Realization review`, `Verification review`, `Focus`, `Reuse`, `Suite`, `Pattern`, `Fill`, `Term`, `Link`, `Resource`, `Mechanism`, `File`, `Folder`, `Unit` and `Kind`. A Check is written as the list item `- Check: <id>`, which is a structure word of its own (see 12.6.1). | `[D:627]`, `[D:716]`, `[L:592]`, `[L:594]`, `[L:662]`, `[L:775]` |
| 12.4.6 | A line that starts with any other word and a colon is prose. | `[D:624]` |
| 12.4.7 | `realization.md` and `verification.md` repeat the heading of the Requirement they speak about and add their part. | `[D:612]` |
| 12.4.8 | The structure words, such as `Requirement`, `Scenario`, `Mechanism`, `Pattern`, `Check` and `Context`, are syntax. They MUST be written in English in every project. | `[D:3694]`, `[D:716]` |

### 12.5 `intent.md`

| # | Rule | Source |
| --- | --- | --- |
| 12.5.1 | The `intent.md` of a capability holds the terms and the Requirements of its capability, under `## Requirement:` headings. | `[D:3715]`, `[L:762]` |
| 12.5.2 | See 12.6.6. | |
| 12.5.3 | A condition is written as the line `Context: <key>=<value>`, under the Requirement or the Scenario that carries it. | `[D:552]`, `[D:556]` |
| 12.5.4 | The `intent.md` of a mechanism MUST open with a heading `# Mechanism: <name>`. It holds `## Requirement:` items with `### Scenario:` under them, exactly like a capability's. The prose under the opening heading states the purpose of the mechanism. | `[L:678]`, `[L:592]`, `[L:762]` |
| 12.5.5 | A Scenario heading MUST stand under the heading of its Requirement. | `[D:3750]` |
| 12.5.6 | A `intent.md` MUST NOT hold a Check. | `[D:3732]`, `[L:762]` |

```markdown
## Requirement: payout-above-the-limit-is-refused
A payout above the account's limit is refused and moves no money.

### Scenario: refusal-moves-no-money
A customer asks for a payout above the account's limit.
The answer is 422 and the account balance is unchanged.
```

```markdown
# Mechanism: shared-cache
Reads of payouts data go through one cache that never floods postgres and never keeps a value older than the last commit.

## Requirement: one-load-per-key
When a key expires, each instance of payouts-api sends at most one query for it to postgres, however many readers ask at once.

### Scenario: expired-key-in-one-instance
A key expires. 200 readers ask for it at once in one instance of payouts-api.
postgres receives one query for the key.
```

### 12.6 `verification.md`

| # | Rule | Source |
| --- | --- | --- |
| 12.6.1 | A Check MUST be declared in `verification.md` as a list item `- Check: <id>` under a Scenario heading, followed by indented lines: `Suite: <name>`, the claim, and optionally `Reuse:`. | `[D:709]`, `[D:715-719]` |
| 12.6.2 | In `verification.md` a Scenario heading MUST stand under the heading of its Requirement, in a capability and in a mechanism alike. | `[D:3750]`, `[L:678]` |
| 12.6.3 | `verification.md` MUST hold nothing but Checks, evidence declarations and `Focus:` lines. | `[D:3721]`, `[L:775]`, `[L:783]` |
| 12.6.4 | A Check declares that its result is never reused with the line `Reuse: never, <reason>`. The reason MUST stand on the same line. | `[D:929]`, `[D:933]` |
| 12.6.5 | The declaration of a suite names its marker form, and a marker names a Check id. | `[D:736]`, `[D:723]`, `[D:3284]` |
| 12.6.6 | An evidence declaration MUST be written as one of the lines `Checks: required`, `Realization review: required` and `Verification review: required`. | `[L:775]`, `[L:777]`, `[D:217]` |
| 12.6.7 | A declaration MUST stand either at the top of the `verification.md` of a capability or of a mechanism, before the first Requirement heading, or under one Requirement heading. | `[L:775]`, `[L:784]` |
| 12.6.8 | A focus MUST be written as the line `Focus: <text>`, indented under the review line it belongs to. | `[L:767]`, `[L:769]` |

```markdown
Checks: required
Verification review: required

## Requirement: payout-summary-is-fresh
Realization review: required
  Focus: the one-second key lifetime, and what happens when an invalidation is lost.
```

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

```markdown
## Requirement: one-load-per-key

### Scenario: expired-key-in-one-instance
- Check: hot-key-loads-once
  Suite: api
  The shared reader alone, in one process, against real Redis and Postgres: 200 concurrent reads of an expired key,
  with the shim counting the queries that reach postgres. Exactly one does. Not shown: several instances.
```

The Check of a use has an id and a suite of its own. `verification.md` carries no mark of the pattern.

### 12.7 Patterns and uses

| # | Rule | Source |
| --- | --- | --- |
| 12.7.1 | The `intent.md` of a pattern MUST open with the heading `# Pattern: <name>`. | `[L:583]`, `[L:762]` |
| 12.7.2 | Under that heading come `Term:` lines at the top, then the statement of the promise, then `## Scenario: <id>` headings. | `[L:583]`, `[D:3803]` |
| 12.7.3 | A `Term:` line MUST have the form `Term: <word>. <definition>`. | `[D:3810]` |
| 12.7.4 | A term MUST be marked in italics, as `*word*`, wherever the pattern's text uses it. | `[D:3812]` |
| 12.7.5 | The `verification.md` of a pattern MUST hold, under each Scenario, its claim as plain prose with no Check id and no suite. | `[D:3804]` |
| 12.7.6 | A use MUST be a Requirement that carries the line `Pattern: <name>`. | `[D:3826]`, `[L:688]` |
| 12.7.7 | A use MUST carry one line `Fill: <term>. <what it is here>` for each term of its pattern. | `[D:3826]` |

```markdown
# Pattern: bounded-staleness
Term: data. what readers see
Term: freshness bound. how long a change may take to reach every reader

After *data* changes, every reader sees the change within *freshness bound*, and no later read shows the older value.

## Scenario: change-reaches-readers-within-the-bound
A reader has seen *data*. *data* changes.
Within *freshness bound* the reader sees the change, and no later read shows the older value.
```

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

### 12.8 `realization.md`

| # | Rule | Source |
| --- | --- | --- |
| 12.8.1 | The `realization.md` of a capability MUST hold its entries under a repeat of the heading of each Requirement. | `[D:612]`, `[D:3728]` |
| 12.8.2 | The `realization.md` of a mechanism MUST open with the heading `# Mechanism: <name>`. A shared part follows. After it MAY come an entry per Requirement. | `[L:592]`, `[P:663]` |
| 12.8.3 | A link MUST be written as `Link: <kind> <address>, <from> to <to>`. A component side MAY follow a component name in parentheses, as in `website (browser)`. | `[L:413]`, `[L:415]`, `[A]` |
| 12.8.4 | A resource MUST be written as `Resource: <kind> <name>, in <area>`, as in `Resource: table payouts, in payouts-db`. | `[L:432]`, `[L:644]`, `[A]` |
| 12.8.5 | A mechanism line MUST be written as `Mechanism: <name>`. | `[L:594]` |
| 12.8.6 | A file line, a folder line and a kind line MUST be written as `File: <path>, in <area>`, `Folder: <path>, in <area>` and `Kind: <kind>, in <area>`. A unit line is written as `Unit: <unit>`. | `[D:2438]`, `[D:3127]`, `[L:716]`, `[L:662]`, `[A]` |
| 12.8.7 | A choice MUST start with the marker `- Choice:`. The reason of the choice MUST stand in the paragraph under the marker. | `[P:573]`, `[D:3250]`, `[L:736]` |

```markdown
## Requirement: payout-summary-is-fresh
Link: route GET /payouts/summary, website (server) to payouts-api
Resource: table payouts, in payouts-db
Resource: keyspace payout-summary, in payouts-cache
Mechanism: shared-cache

- Choice: summary keys live in the cache for at most one second.
  An invalidation lost while the cache is down can then never outlive the freshness bound.
```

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

---

## 13. Not covered by this draft

Status: Development.

This section lists what the draft leaves out. It states no rules.

- Execution contexts: the product keys a component reads, the values it reports, and the files that declare them.
- Shims: the program per component that reports and sets values.
- The Azimuth Collector: the one-shot reader of components in a deployment.
- The server: records, pages, merge gate, grants, runners and the work log.
- Deployments and releases: how evidence applies to a running system, and image scans. A Check that reads a system its launch did not start cannot carry a condition. `[L:794]`, `[L:796]`, `[D:1306]`
- Lanes and gates: what runs when, and the referee that re-runs kept Checks.
- Changes and initiatives: the branch, the plan, the proposal, the hand over and the exploration.
- Packages: a package may carry patterns, kinds of form, structure profiles and apparatus. Their format, pinning, distribution and adoption by an agent are not specified.
- Sessions of manual testing: a person's session on a deployment, and imports from testing tools.
- Kinds of form: the definition of state models, decision tables and similar, and the rules of the file a package would ship.
- Change classes: how a change is graded is not covered. The rule waiting for them: removing or loosening a declaration in `verification.md` is class D, like removing a Check (design.md 4394), and adding one stays class C. `[L:781]`
- Challenges: the attacks on Checks and on code.
- Attention and questions: what guides a reviewer and what only a person answers.
- The catalogue of lint findings, and the commands of the command line.
- Components that sit in their own files, and the reading of a component's report.
- The deferral of a failed Check, and how a server decides what a failure costs.
