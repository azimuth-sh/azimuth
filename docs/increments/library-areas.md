# alpha.14, library areas: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers step 26b of the alpha.14 build order. Before the step, one section lists the field names and values that this list proposes. The section of the step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. The tests run the core over `graph-1` documents of the test graph builder, and the rows on the .NET fixture and the Aspire wiring also run behind the `dotnet` feature.

Status of this list: read and accepted by a person on 2026-12-30.

## Field names and values this list proposes

The design leaves these to the step that builds them. Each is a proposal for the maintainer to accept.

| Field or value | Holds |
| --- | --- |
| `rule` in `structure-lint-1` for an offer of a library area | `an-area-of-no-component-offers-nothing`. The finding stands at the `file` and `line` of the offer, and its `message` names the area, the unit and the address without a component |
| `rule` in `structure-lint-1` for a reference into an area of a component other than the referencing unit's own | `code-references-only-its-own-component-and-libraries`. The finding stands at the `file` and `line` of the reference, and its `message` names the area of the referencing unit, the area of the referenced unit and each referenced unit. A reference whose `to_line` two units hold gives one finding that names both |
| `rule` in `structure-lint-1` for a started project in a library area | `a-started-project-lies-in-an-area-of-a-component`. The finding stands at the `file` and `line` of the call of `AddProject` in the AppHost, names the project and its folder, and has `stops_merge` `true` |
| `library_projects` of `graph-1` (.NET) | the projects that the AppHost starts and whose folder lies in a library area, each with `project`, its `folder`, and `file` and `line` of the call of `AddProject`. The core turns each entry into the finding above |
| `rule` in `structure-lint-1` for a side that the component does not declare | `a-library-link-end-has-a-declared-side`. The finding stands at the `file` and `line` of the need, and its `message` names the kind and the component |
| the reading error for two components | the message of today with "belongs to at most one component" in place of "belongs to one component" |
| `offers` of `graph-1` in a library area | read as in any area. The core drops each of them after the finding, so `structure-facts-1` prints no offer of a library area |
| `link` rows of a need in a library area | one row for each component that reaches the need's unit, in the order of the components in the project file |

## Step 26b. Library areas

| Behavior | Quote from the design |
| --- | --- |
| An area with a `profile` that no component lists is read with no reading error, and `azimuth lint` has no finding about it | **An area with a `profile` that no component lists is a library area.** |
| `azimuth structure units` lists the units of a library area under its area | Its profile reads the files under its mounts and no component. |
| `azimuth structure facts` prints the references and needs of a library area under its area | Its profile reads the files under its mounts and no component. |
| An offer that the graph of a library area holds is a finding of structure lint with `rule` `an-area-of-no-component-offers-nothing`, at the offer's file and line | **An area of no component offers nothing.** |
| `azimuth structure facts` prints no offer of a library area | Structure lint reports each such offer at its file and line, and the core drops it, so no link and no printed offer holds it. |
| A need whose address only an offer of a library area would meet gives no `link` row | A need for its address meets no offer, so the need's Check stays unnarrowed. |
| Inside a managed folder of the library area such a finding stops the merge | **Inside a managed folder every rule applies.** |
| Outside the managed folders such a finding only warns, and the command ends with status 0 | **Outside managed folders, a structure rule only warns:** its findings are shown, and they fail nothing. |
| A need in a library area whose unit one component reaches gives one `link` row whose `from_component` is that component | **A need in a library area gives one `link` row for each component that reaches its unit.** |
| A need in a library area whose unit two components reach gives two `link` rows, one with each component as `from_component` | **A need in a library area gives one `link` row for each component that reaches its unit.** |
| A component reaches a need's unit also through units of its own area and of the library that lie between them | **A component reaches a unit of a library area when code in an area of the component reaches that unit by references.** |
| A component reaches a need's unit also through a unit of a second library area | The references may pass through another library area. |
| The `to_component` of such a row is the component in front of the need's address, as the graph builder gives it | The to end stays as the graph builder gives it. |
| The `from_side` of such a row is the `side` of the kind of the need's unit | That component is the row's `from_component`, and the side of the unit's kind is its `from_side`. |
| A need in a library area whose unit no component reaches gives no `link` row | A need whose unit no component reaches gives no `link` row. |
| A rule over `link` rows with `from_component = "worker"` reports a need in a library area that `worker` reaches | so the line `Link: route GET /api/payouts/{id}, worker to api` matches it |
| A `link` row of a need in a library area whose `from_component` does not list its `from_side` in `sides` is a finding with `rule` `a-library-link-end-has-a-declared-side`, at the need's file and line | **Structure lint reports a `link` row of a need in a library area whose `from_component` does not declare its `from_side`.** |
| The message of that finding names the kind of the need's unit and the component | The finding stands at the need and names the kind and the component. |
| A `link` row whose `from_component` lists its `from_side` gives no such finding | `website` reaches a `fetch` in such a unit, and it declares the sides `browser` and `server`, so the row gives no finding. |
| A unit of a code role in an area of one component that references a unit in an area of another component is a finding with `rule` `code-references-only-its-own-component-and-libraries`, at the reference's file and line | **Code references only areas of its own component and library areas.** |
| A unit of a code role in a library area that references a unit in an area of a component is a finding with the same `rule` | A library area belongs to no component, so every reference from its code into an area of a component is a finding: a library depends on no component. |
| A reference from a unit of a library area into another library area gives no such finding | **Code references only areas of its own component and library areas.** |
| The message of that finding names the area of the referencing unit, the area of the referenced unit and the referenced unit | The finding names both areas and the referenced unit, and inside a managed folder it stops the merge. |
| Inside a managed folder such a finding stops the merge, and outside it only warns | The finding names both areas and the referenced unit, and inside a managed folder it stops the merge. |
| A reference from a unit of the role test or apparatus into an area of another component gives no such finding, also from a library area | Tests and apparatus may reference another component, because a test may start several components in its process. |
| A reference between two areas of one component gives no such finding | Structure lint reports a unit of a code role that references a unit in an area of a component to which the unit's own area does not belong. |
| A reference from an area of a component into a library area gives no such finding | Taking `domain` out of the `areas` of `api` makes it a library area, and the finding goes. |
| A reference into a file of a component's area that no graph covers gives no such finding | **A reference into a file that no graph covers reaches no unit.** |
| An implementation of an interface of a component's area gives no such finding | **For rules, an implementation is not a reference.** |
| `azimuth structure guide` of a library area prints the rule on offers in the group of the whole area | It prints the rule on offers in the group of the whole area too, and only for a library area. |
| `azimuth structure guide` of an area of a component does not print the rule on offers | It prints the rule on offers in the group of the whole area too, and only for a library area. |
| `azimuth structure guide` of an area of a component and of a library area prints the rule on references in the groups of the roles operation, shared, private, global and setup | **The core rules about code are eight.** |
| The rule on offers is printed with its `says` and the `author_guide` that the core holds | Map a route and write its handler in an area of the component that serves the route. |
| The rule on references is printed with its `says` and the `author_guide` that the core holds | Call another component over a link. Put code that several components use into a library area, which no component lists, and keep that code free of references to any component. |
| In the .NET fixture, where `domain` is a library area, structure lint gives no finding of the rule on references | Taking `domain` out of the `areas` of `api` makes it a library area, and the finding goes. |
| In the .NET fixture with `domain` listed in the `areas` of `api`, the call of `PayoutSchedule.Next` in `worker` is a finding of the rule on references | Structure lint reports the call in `worker` and names the areas `worker` and `domain` and the unit `PayoutSchedule`. |
| A call in a file of a library that two started projects run, where the AppHost fills the base of only one of them, gets the component of that fill | **A call in code that several started projects run takes the component that their wiring gives.** |
| A project that runs the file and whose setting of the base the AppHost does not fill adds no component | A project that fills no setting of the base adds nothing. |
| Such a call is unread where the two projects fill the base with two different components | Where two projects fill the base with two different components, the call is unread. |
| In a library area the .NET builder reads the files of a global kind as global units, and reports no start roots | **In a library area the .NET graph builder reads the files of a global kind as global units, and never as start-up code.** |
| In a library area a kind with `run_by_start_up = true` matches no type, also a type that the start-up of a component runs | So the builder of a library area reports no start roots, and `run_by_start_up` matches nothing there. |
| In an area of a component a file of a global kind is still read as start-up code | Start-up exists only in an area of a component, because only a component starts. |
| A project that the AppHost starts and whose folder lies in a library area is a finding of structure lint with `rule` `a-started-project-lies-in-an-area-of-a-component`, at the call of `AddProject` | **A project that the AppHost starts and whose folder lies in a library area is a finding of structure lint.** |
| The message of that finding names the project | The finding stands at the call of `AddProject`, names the project, and stops the merge wherever it stands. |
| The finding stops the merge also where the AppHost lies outside every managed folder | The finding stands at the call of `AddProject`, names the project, and stops the merge wherever it stands. |
| A call in that project by a base that only its wiring would fill is unread | The wiring reader does not read the wiring of that project, so a call in it whose component only that wiring would give stays unread. |

| Replaces | In |
| --- | --- |
| An area with a `profile` that no component lists is a reading error | `alpha-14-structure.md` |
