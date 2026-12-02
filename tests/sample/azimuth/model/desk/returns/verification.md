### Requirement: late-return-owes-a-fine
#### Scenario: late-return-is-fined
- Check: late-return-is-fined
  Suite: desk-checks
  A return three days late records a fine of three days.

#### Scenario: on-time-return-is-free
- Check: on-time-return-is-free
  Suite: desk-checks
  A return on the due date or earlier records no fine.
