---
title: "Test vectors: National Number (Jordan)"
identifier: al-urdun-al-raqm-al-watani
version: 0.1.0
status: accepted
---

# Test vectors: National Number (Jordan)

Every row is a test that an implementation MUST pass ([REQ-30](requirements.md#req-30),
[REQ-31](requirements.md#req-31)). The same vectors are in
[test-vectors.json](../test-vectors.json). Each comes from the reference implementation's
documentation and tests and is checked against it. Inputs are shown in backticks;
"(empty string)" is the empty string, and `\|` stands for a vertical bar.

## Worked examples

`Expected` is `Ok` (valid) or the error kind `validate(input)` reports. `Compact form` is
`compact(input)`.

| ID | Input | Expected | Compact form |
|---|---|---|---|
| <a id="tv-1"></a>TV-1 | `9571012345` | `Ok` | `9571012345` |
| <a id="tv-2"></a>TV-2 | `957101234` | `Length` | `957101234` |
| <a id="tv-3"></a>TV-3 | `§571012345` | `Characters` | `§571012345` |

## Compact examples

| ID | Input | `compact(input)` |
|---|---|---|
| <a id="cv-1"></a>CV-1 | `9571012345` | `9571012345` |
