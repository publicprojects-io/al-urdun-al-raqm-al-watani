## Steps

The input `s` is the compact form of the value (see [Normalization](format.md#normalization)).

This identifier is checked for format only: no check digit is published, so no checksum is applied.

1. **Characters and length.** Every character of `s` must be an ASCII digit, else report
   `Characters`; `len(s)` must be 10, else report `Length`. This is
   `check_digits(s, [10])`.
2. Accept.

## Pseudocode

```text
function validate_compact(s):
    check_digits(s, [10])                                     # Characters, Length
    accept
```

## Notes

- Non-ASCII input: a non-ASCII character is never a digit, so it fails step 1 and is always
  reported as `Characters`; so is the empty string. Any string of 10 ASCII digits is accepted.
- Numbers issued before 2000 begin with three digits of the year of birth and a sex digit;
  later numbers are sequential. Neither layout is checked.
