# Azimuth Server map

| Change or initiative | Takes from | After |
| --- | --- | --- |
| azimuth-has-a-model | Request; First model; Components | |
| initiative server-access | First model; Users and operation; Capabilities; Components; Access and rights; Trust in records; Languages and regions; Personal data | azimuth-has-a-model |
| initiative server-delivery | First model; Users and operation; Components; Delivery; Failure and recovery; Personal data | initiative server-access |
| initiative server-records | First model; Users and operation; Specification, protocol and server; Capabilities; Components; Access and rights; Trust in records; Failure and recovery; Languages and regions; Personal data | initiative server-access |
| initiative server-evidence | First model; Capabilities; Components; Access and rights; Trust in records; Languages and regions | initiative server-records |
| initiative server-changes | First model; Specification, protocol and server; Capabilities; Components; Access and rights; Trust in records; Languages and regions; Personal data | initiative server-evidence |
| initiative server-merge-gate | First model; Capabilities; Components; Access and rights; Failure and recovery; Languages and regions; Delivery | initiative server-changes, initiative server-delivery |
| initiative server-statistics | First model; Capabilities; Components; Access and rights; Languages and regions | initiative server-evidence |
| initiative server-deployments | First model; Capabilities; Components; Access and rights; Trust in records; Languages and regions | initiative server-evidence |
| initiative server-hosting | First model; Users and operation; Capabilities; Components; Access and rights; Languages and regions; Personal data; Delivery | initiative server-access, initiative server-delivery |
| initiative server-deployment-gate | First model; Capabilities; Components; Access and rights; Languages and regions | initiative server-changes, initiative server-deployments |
| initiative server-failure-reports | First model; Capabilities; Components; Access and rights; Languages and regions | initiative server-evidence |
| initiative server-work-log | First model; Specification, protocol and server; Capabilities; Components; Access and rights; Trust in records; Languages and regions; Personal data | initiative server-records |
| initiative server-autonomy | First model; Capabilities; Components; Access and rights; Trust in records; Languages and regions | initiative server-merge-gate, initiative server-deployments, initiative server-work-log |

## Not cut yet

- The parts of the core that no server change touches.
- The paid service: plans, billing, and what a paying team gets.
- How other teams install the server.
- Several models in one repository, when a team with unrelated products in one repository needs it.
- Logs and reports: what they may contain, and how long they are kept.
- Public pages of open-source projects: what a visitor with no account may see.
- Roles for teams, and sign-on through a company's own identity provider.
- Personal data of students: the countries where it must be stored, a representative in the EU, and the terms and privacy pages.
- Documents that must agree with the model, such as the Specification and the Protocol: a feature of the core, tried by hand on the Protocol in `server-records` first.
