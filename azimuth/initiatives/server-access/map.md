# Azimuth Server access map

| Change or initiative | Takes from | After |
| --- | --- | --- |
| server-starts | Request; Capabilities; Building blocks; Website and API; Personal data | |
| first-owner-signs-in | Capabilities; Sign-in; The first owner; Projects; Sessions; Building blocks; Rights; Separating organizations; Website and API; Personal data | server-starts |
| projects | Capabilities; People in an organization; Projects; Building blocks; Rights; Separating organizations; Website and API; Personal data | first-owner-signs-in |
| project-tokens | Capabilities; Projects; Tokens; Building blocks; Rights; Separating organizations; Website and API; Personal data | projects |
| organization-owners | Capabilities; The first owner; People in an organization; Tokens; Sessions; Building blocks; Rights; Separating organizations; Website and API; Personal data | project-tokens |
| own-sessions | Capabilities; Sessions; Building blocks; Rights; Website and API; Personal data | first-owner-signs-in |

## Not cut yet

- Sign-in with GitHub, which does not speak OpenID Connect: whether students need it.
- A second sign-in for one account, for a person who changes the sign-in service or loses their account there.
- Changing the short name of an organization or a project.
- Deleting a project or an organization, although no request removes records.
- Scopes for tokens, such as only fetching.
- CI without a stored token, through the identity that its git host gives it.
