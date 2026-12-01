### Requirement: loan-limit-holds
#### Scenario: sixth-loan-is-refused
- Check: sixth-loan-is-refused
  Suite: desk-checks
  The desk refuses a sixth loan to a borrower who holds five.

#### Scenario: returned-book-frees-a-slot
- Check: returned-book-frees-a-slot
  Suite: desk-checks
  After one return the desk lends again to a borrower who held five loans.
