---
title: "Identifier: National Number (Jordan)"
identifier: al-urdun-al-raqm-al-watani
version: 0.1.1
status: accepted
---

# Identifier: National Number (Jordan)

| | |
|---|---|
| Country | Jordan |
| Country (native) | الأردن (al-Urdun) |
| ISO 3166 code | `JO` |
| Identifier | National Number |
| Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length` |

## Description

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Where it is found

Printed on the Jordanian national identity card, the family book and the passport.

## Validation is not verification

A value that passes `validate` is well formed. Only the issuing authority can say whether it was
issued, whether it is current, and to whom it belongs.

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
  and validator the family follows.
- The reference implementation, the Rust crate [`al-urdun-al-raqm-al-watani`](https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/rust).
