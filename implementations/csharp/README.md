# PublicProjects.AlUrdunAlRaqmAlWatani

Validate the **National Number** of **Jordan** — الرقم الوطني (al-Raqm al-Waṭanī) (الأردن (al-Urdun)) — in C#.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C# twin of the Rust crate [`al-urdun-al-raqm-al-watani`](https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/rust): same rules, same results.

## Introduction

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

**Where to find it:** Printed on the Jordanian national identity card, the family book and the passport.

| | |
|---|---|
| Country | Jordan (الأردن (al-Urdun)), ISO 3166 code `JO` |
| Identifier | National Number |
| Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
| Check digit | none published; format rules only |

People mistype identifiers. A check digit, where the scheme has one, catches most single-digit
mistakes and swapped neighbours; format and date rules catch much of the rest. Validating at
the point of entry turns a silent data-quality problem into an immediate, specific message.

Validation is not verification. A valid value is well formed; only the issuing authority can say
whether it was issued, and to whom.

## Installation

```sh
dotnet add package PublicProjects.AlUrdunAlRaqmAlWatani
```

The package targets .NET 8 or later. Everything is in the `PublicProjects` namespace, under names unique to this identifier, so it can be used alongside the other identifier packages of this family.

## Quick start

```csharp
using PublicProjects;

// A well-formed value passes.
AlUrdunAlRaqmAlWatani.Validate("9571012345"); // null
AlUrdunAlRaqmAlWatani.IsValid("9571012345"); // true

// A malformed value fails with the rule it broke.
AlUrdunAlRaqmAlWatani.Validate("\u00a7571012345"); // AlUrdunAlRaqmAlWataniError.Characters
```

## Tutorial

### 1. Validate what the user typed

```csharp
using PublicProjects;
using Xunit;

var typed = "9571012345";
if (AlUrdunAlRaqmAlWatani.Validate(typed) is null)
{
    // Accept the value.
}
Assert.True(AlUrdunAlRaqmAlWatani.IsValid(typed));
```

### 2. Tell the user what is wrong

```csharp
using PublicProjects;
using Xunit;

static string Message(AlUrdunAlRaqmAlWataniError error) => error switch
{
        AlUrdunAlRaqmAlWataniError.Characters => "This number contains characters that are not allowed.",
        AlUrdunAlRaqmAlWataniError.Length => "This number has the wrong number of characters.",
        AlUrdunAlRaqmAlWataniError.Checksum => "This number looks mistyped: its check digit does not match.",
        AlUrdunAlRaqmAlWataniError.Date => "The date of birth in this number is not a real date.",
        AlUrdunAlRaqmAlWataniError.Structure => "This number does not follow the issuing rules.",
    _ => "This number is not valid.",
};

var error = AlUrdunAlRaqmAlWatani.Validate("\u00a7571012345");
Assert.Equal("This number contains characters that are not allowed.", error is { } e ? Message(e) : "");
```

### 3. Keep the validated value

```csharp
using PublicProjects;
using Xunit;

static string Record(AlUrdunAlRaqmAlWatani id) => $"stored {id.Value.Length} characters";

var id = AlUrdunAlRaqmAlWatani.Parse("9571012345");
Assert.Equal("9571012345", id.Value);
Assert.Equal("stored 10 characters", Record(id));
```

### 4. Normalize before storing

```csharp
using PublicProjects;
using Xunit;

Assert.Equal("9571012345", AlUrdunAlRaqmAlWatani.Compact("9571012345"));
```

### 5. Check many values at once

```csharp
using PublicProjects;
using Xunit;

string[] inputs = ["9571012345", "\u00a7571012345", ""];
var accepted = inputs.Where(AlUrdunAlRaqmAlWatani.IsValid).ToArray();
Assert.Equal(new[] { "9571012345" }, accepted);

var problems = inputs.Select(AlUrdunAlRaqmAlWatani.Validate).Where(error => error is not null).ToArray();
Assert.Equal(2, problems.Length);
```

### 6. Catch an invalid value

```csharp
using PublicProjects;
using Xunit;

var thrown = Assert.Throws<AlUrdunAlRaqmAlWataniException>(() => AlUrdunAlRaqmAlWatani.Parse("\u00a7571012345"));
Assert.Equal(AlUrdunAlRaqmAlWataniError.Characters, thrown.Error);
Assert.False(AlUrdunAlRaqmAlWatani.TryParse("\u00a7571012345", out _));
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `9571012345` | `null` |
| `957101234` | `AlUrdunAlRaqmAlWataniError.Length` |
| `§571012345` | `AlUrdunAlRaqmAlWataniError.Characters` |

## Format

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Validation rules

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `AlUrdunAlRaqmAlWataniError.Characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§571012345` |
| `AlUrdunAlRaqmAlWataniError.Length` | too few or too many characters once separators are removed | `957101234` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `AlUrdunAlRaqmAlWatani.Validate(string) : AlUrdunAlRaqmAlWataniError?` | Check a value; on failure, name the rule it broke. |
| `AlUrdunAlRaqmAlWatani.IsValid(string?) : bool` | Check a value when only yes or no matters. |
| `AlUrdunAlRaqmAlWatani.Compact(string) : string` | The normalized form that is validated and stored. |
| `AlUrdunAlRaqmAlWatani` | A validated value: `Parse` (throws), `TryParse`, `Value`, `ToString`, equality; implements `IParsable`. |
| `AlUrdunAlRaqmAlWataniError` | `Characters`, `Length`, `Checksum`, `Date`, `Structure`. |
| `AlUrdunAlRaqmAlWatani.Describe(AlUrdunAlRaqmAlWataniError) : string` | A fixed description of each error kind. |
| `AlUrdunAlRaqmAlWataniException` | Thrown by `Parse`; `Error` names the rule. Extends `FormatException`. |

A null string is a programming error, not invalid data: `Validate`, `Compact` and `Parse` throw `ArgumentNullException`, while `IsValid` and `TryParse` return false. Full documentation is in the XML documentation comments.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the XML documentation and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Nullable reference types, warnings as errors, and the recommended .NET analyzers; trimming- and AOT-compatible.
- **Same as Rust.** Results match the Rust crate `al-urdun-al-raqm-al-watani` for every input.

## Privacy and security

A national identifier is personal data, and in many countries a sensitive one. Validate it where
it is entered; store it only where it is needed; keep it out of logs, URLs, analytics and error
messages. This package never logs, stores or transmits anything, and its errors carry no part
of the input.

## Limitations

- A valid value is well formed, not necessarily issued, current or belonging to the person who
  presents it. Only the issuing authority can confirm that.
- Only published rules are applied. This scheme publishes no check-digit algorithm, so format rules are all that can be checked.
- Rules follow the scheme as documented in the references below; issuing practice can change.

## Development

```sh
dotnet test     # unit tests, worked examples and the README examples
dotnet pack -c Release
```

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- [Specification](spec/index.md)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
