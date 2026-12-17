//! # National Number — Jordan
//!
//! Validate the National Number of Jordan (الرقم الوطني (al-Raqm al-Waṭanī)).
//!
//! Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
//! with three digits of the year of birth and a sex digit; numbers issued since 2000 are
//! sequential. No check digit is published, so only the length and digits can be checked.
//!
//! **Where to find it:** Printed on the Jordanian national identity card, the family book and the
//! passport.
//!
//! |  |  |
//! |---|---|
//! | Country | Jordan (الأردن (al-Urdun)), ISO 3166 code `JO` |
//! | Identifier | National Number |
//! | Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
//! | Check digit | none published; format rules only |
//! | Errors this crate can report | [`Error::Characters`], [`Error::Length`] |
//!
//! ## Format
//!
//! Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
//! with three digits of the year of birth and a sex digit; numbers issued since 2000 are
//! sequential. No check digit is published, so only the length and digits can be checked.
//!
//! ## Validation rules
//!
//! Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
//! with three digits of the year of birth and a sex digit; later numbers are sequential. No check
//! digit is published, so only the length and the digits are checked.
//!
//! The rules are tried in order and the first one broken is reported:
//!
//! - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
//! - [`Error::Length`]: too few or too many characters once separators are removed.
//!
//! A string that breaks a rule is invalid data, so it is reported, never repaired: nothing is
//! trimmed to length, padded, re-cased or guessed. A value that passes is well formed; it does not
//! prove that the identifier was issued, or that it belongs to the person presenting it.
//!
//! ## Normalization
//!
//! The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
//! See [`compact`].
//!
//! ## Quick start
//!
//! ```
//! use al_urdun_al_raqm_al_watani::{is_valid, validate, Error};
//!
//! assert_eq!(validate("9571012345"), Ok(()));
//! assert!(is_valid("9571012345"));
//! assert_eq!(validate("§571012345"), Err(Error::Characters));
//! ```
//!
//! ## Handling errors
//!
//! Every [`Error`] variant names the rule that failed, so a form can say exactly what is wrong.
//!
//! ```
//! use al_urdun_al_raqm_al_watani::{validate, Error};
//!
//! match validate("9571012345") {
//!     Ok(()) => println!("valid"),
//!     Err(Error::Characters) => println!("characters: {error_text}", error_text = Error::Characters),
//!     Err(Error::Length) => println!("length: {error_text}", error_text = Error::Length),
//!     Err(other) => println!("invalid: {other}"),
//! }
//! ```
//!
//! ## Keeping a validated value
//!
//! [`AlUrdunAlRaqmAlWatani`] holds an identifier that has passed [`validate`], in its [`compact`]
//! form, so code that
//! receives one never needs to validate it again.
//!
//! ```
//! use al_urdun_al_raqm_al_watani::AlUrdunAlRaqmAlWatani;
//!
//! let id: AlUrdunAlRaqmAlWatani = "9571012345".parse()?;
//! assert_eq!(id.as_str(), "9571012345");
//! # Ok::<(), al_urdun_al_raqm_al_watani::Error>(())
//! ```
//!
//! ## Worked examples
//!
//! ```
//! use al_urdun_al_raqm_al_watani::{validate, Error};
//!
//! assert_eq!(validate("9571012345"), Ok(()));
//! assert_eq!(validate("957101234"), Err(Error::Length));
//! assert_eq!(validate("§571012345"), Err(Error::Characters));
//! ```
//!
//! ## Privacy
//!
//! A national identifier is personal data. Validate it where it is entered, store it only where
//! it is needed, and keep it out of logs, URLs and error messages. This crate never logs, stores or
//! transmits anything; [`Error`] values carry no part of the input.
//!
//! ## Specification
//!
//! The contract this crate implements, with every rule and worked example, is in `spec/index.md`
//! in the crate's source. The spec is the source of truth: a change to a rule changes the spec,
//! the code, this documentation and the tests together.
//!
//! ## References
//!
//! - [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
//! - Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
//!   and validator this crate follows.
//!
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::pedantic)]

use core::fmt;
use core::str::FromStr;

/// Why an identifier failed validation: which rule it broke.
///
/// [`validate`] reports the first rule broken. The variants are the same in every identifier
/// crate of this family, so code that handles several identifiers can treat their errors alike.
/// An `Error` carries no part of the rejected input, so it is safe to log.
///
/// # Examples
///
/// ```
/// use al_urdun_al_raqm_al_watani::{validate, Error};
///
/// let error = validate("§571012345").unwrap_err();
/// assert_eq!(error, Error::Characters);
/// assert_eq!(error.to_string(), "characters that cannot appear in this identifier");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    /// Characters that cannot appear in this identifier. This crate reports it for a character
    /// outside the identifier's alphabet, such as a letter where only digits belong, a lower-case
    /// letter, or a symbol.
    ///
    /// ```
    /// assert_eq!(al_urdun_al_raqm_al_watani::validate("§571012345"), Err(al_urdun_al_raqm_al_watani::Error::Characters));
    /// ```
    Characters,

    /// The wrong number of characters. This crate reports it for too few or too many characters
    /// once separators are removed.
    ///
    /// ```
    /// assert_eq!(al_urdun_al_raqm_al_watani::validate("957101234"), Err(al_urdun_al_raqm_al_watani::Error::Length));
    /// ```
    Length,

    /// The check digit or check letter does not match. This identifier's rules never report this
    /// variant; it exists so that every identifier crate has the same error type.
    Checksum,

    /// An embedded date of birth that is not a real calendar date. This identifier's rules never
    /// report this variant; it exists so that every identifier crate has the same error type.
    Date,

    /// Another structural rule of the scheme (an unassigned prefix, a reserved block, an impossible
    /// serial). This identifier's rules never report this variant; it exists so that every
    /// identifier crate has the same error type.
    Structure,
}

/// Writes a short lower-case description of the rule that failed, suitable for a log line or
/// as the basis of a user-facing message.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Characters => "characters that cannot appear in this identifier",
            Self::Length => "the wrong number of characters",
            Self::Checksum => "the check digit or check letter does not match",
            Self::Date => "an embedded date that is not a real calendar date",
            Self::Structure => "a structural rule of the scheme is broken",
        })
    }
}

/// `Error` is a standard error, so it works with `?`, `Box<dyn std::error::Error>` and error
/// reporting crates.
impl std::error::Error for Error {}

/// Short alias used by the validator below, so that each rule reads `Err(E::Checksum)`.
type E = Error;

/// Validates a National Number (Jordan).
///
/// Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
/// with three digits of the year of birth and a sex digit; later numbers are sequential. No check
/// digit is published, so only the length and the digits are checked.
///
/// The value is first reduced to its [`compact`] form; the rules then run in order and the
/// first one broken is returned.
///
/// # Arguments
///
/// * `value` — the identifier as typed or stored, with or without separators.
///
/// # Returns
///
/// `Ok(())` when every rule passes. A passing value is well formed; it is not proof that the
/// identifier was issued.
///
/// # Errors
///
/// - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
/// - [`Error::Length`]: too few or too many characters once separators are removed.
///
/// # Examples
///
/// ```
/// use al_urdun_al_raqm_al_watani::{validate, Error};
///
/// assert_eq!(validate("9571012345"), Ok(()));
/// assert_eq!(validate("§571012345"), Err(Error::Characters));
/// ```
pub fn validate(value: &str) -> Result<(), Error> {
    // Separators are removed first, then the identifier's own rules run on what remains.
    validate_compact(&compact(value))
}

/// True when [`validate`] accepts the identifier.
///
/// Use it where only a yes or no is needed, such as filtering a list; use [`validate`] when the
/// reason for a rejection matters.
///
/// # Examples
///
/// ```
/// use al_urdun_al_raqm_al_watani::is_valid;
///
/// assert!(is_valid("9571012345"));
/// assert!(!is_valid(""));
/// ```
#[must_use]
pub fn is_valid(value: &str) -> bool {
    validate(value).is_ok()
}

/// A National Number (Jordan) that has passed [`validate`], held in its
/// [`compact`] form.
///
/// The only ways to make one are [`AlUrdunAlRaqmAlWatani::parse`], [`str::parse`] and [`TryFrom<&str>`], and each
/// validates first, so holding a `AlUrdunAlRaqmAlWatani` proves the value is well formed. Equality, ordering
/// and hashing use the compact form, so two spellings of the same identifier compare equal.
///
/// # Examples
///
/// ```
/// use al_urdun_al_raqm_al_watani::AlUrdunAlRaqmAlWatani;
///
/// let id: AlUrdunAlRaqmAlWatani = "9571012345".parse()?;
/// assert_eq!(id.as_str(), "9571012345");
/// assert_eq!(id.to_string(), "9571012345");
/// # Ok::<(), al_urdun_al_raqm_al_watani::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlUrdunAlRaqmAlWatani(String);

impl AlUrdunAlRaqmAlWatani {
    /// Validates the identifier and keeps its [`compact`] form.
    ///
    /// # Errors
    ///
    /// The first rule the identifier breaks, as an [`Error`]; see [`validate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use al_urdun_al_raqm_al_watani::{AlUrdunAlRaqmAlWatani, Error};
    ///
    /// assert!(AlUrdunAlRaqmAlWatani::parse("9571012345").is_ok());
    /// assert_eq!(AlUrdunAlRaqmAlWatani::parse("§571012345"), Err(Error::Characters));
    /// ```
    pub fn parse(value: &str) -> Result<Self, Error> {
        let normalized = compact(value);
        validate_compact(&normalized)?;
        Ok(Self(normalized))
    }

    /// The identifier in its [`compact`] form.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = al_urdun_al_raqm_al_watani::AlUrdunAlRaqmAlWatani::parse("9571012345").unwrap();
    /// assert_eq!(id.as_str(), "9571012345");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The identifier in its [`compact`] form, as an owned string.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = al_urdun_al_raqm_al_watani::AlUrdunAlRaqmAlWatani::parse("9571012345").unwrap();
    /// assert_eq!(id.into_string(), "9571012345");
    /// ```
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// Parses with [`AlUrdunAlRaqmAlWatani::parse`], so `"...".parse::<AlUrdunAlRaqmAlWatani>()` validates.
impl FromStr for AlUrdunAlRaqmAlWatani {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Converts with [`AlUrdunAlRaqmAlWatani::parse`], so `AlUrdunAlRaqmAlWatani::try_from("...")` validates.
impl TryFrom<&str> for AlUrdunAlRaqmAlWatani {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Writes the [`compact`] form, without separators.
impl fmt::Display for AlUrdunAlRaqmAlWatani {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Borrows the [`compact`] form.
impl AsRef<str> for AlUrdunAlRaqmAlWatani {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
///
/// [`validate`] calls this first, and [`AlUrdunAlRaqmAlWatani`] stores its result. It never fails and never
/// panics: validation, not normalization, decides whether the value is acceptable. Applying it
/// twice gives the same result as applying it once.
///
/// # Examples
///
/// ```
/// assert_eq!(al_urdun_al_raqm_al_watani::compact("9571012345"), "9571012345");
/// ```
#[must_use]
pub fn compact(value: &str) -> String {
    strip_separators(value)
}

// ---------------------------------------------------------------------------------------------
// The validator. It receives the compact form and applies the scheme's rules in order,
// returning the first rule broken. Every slice it takes is preceded by a character or
// length check, so slicing never splits a multi-byte character and never panics.

fn validate_compact(s: &str) -> Result<(), E> {
    // Format only: ten digits. No check digit is applied because none is published.
    check_digits(s, &[10])
}

// ---------------------------------------------------------------------------------------------
// Private helpers. Each identifier crate carries its own copy of the helpers it uses, so the
// crates share no code and have no dependencies.

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
fn strip_separators(value: &str) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-' | '/'))
        .collect()
}

/// True when `s` is non-empty and every character is an ASCII digit.
fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Every character a digit (else `Characters`), and one of the allowed lengths (else `Length`).
fn check_digits(s: &str, lengths: &[usize]) -> Result<(), Error> {
    if !is_digits(s) {
        return Err(Error::Characters);
    }
    if !lengths.contains(&s.len()) {
        return Err(Error::Length);
    }
    Ok(())
}

/// The README's code examples, compiled and run as doctests so that the README cannot drift
/// from the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The documented example is valid, and every constructor agrees with `validate`.
    #[test]
    fn example_is_valid() {
        assert_eq!(validate("9571012345"), Ok(()));
        assert!(is_valid("9571012345"));
        let id = AlUrdunAlRaqmAlWatani::parse("9571012345").unwrap();
        assert_eq!(id.as_str(), compact("9571012345"));
        assert_eq!(id.as_str(), "9571012345");
        assert_eq!(id.to_string(), id.as_ref());
        assert_eq!(
            AlUrdunAlRaqmAlWatani::try_from("9571012345"),
            Ok(id.clone())
        );
        assert_eq!(
            "9571012345".parse::<AlUrdunAlRaqmAlWatani>(),
            Ok(id.clone())
        );
        assert_eq!(id.into_string(), compact("9571012345"));
    }

    /// Every worked example in the spec gives the documented result.
    #[test]
    fn worked_examples() {
        assert_eq!(validate("9571012345"), Ok(()));
        assert_eq!(validate("957101234"), Err(E::Length));
        assert_eq!(validate("§571012345"), Err(E::Characters));
    }

    /// Invariant: `compact` is idempotent, and validating a value or its compact form agrees.
    #[test]
    fn compact_is_idempotent() {
        for (value, _) in WORKED {
            let once = compact(value);
            assert_eq!(compact(&once), once);
            assert_eq!(validate(value), validate(&once));
        }
    }

    /// Invariant: validation is total. No input panics, including multi-byte characters at
    /// every position and strings of every length up to well past the identifier's.
    #[test]
    fn never_panics() {
        let example: Vec<char> = "9571012345".chars().collect();
        for i in 0..example.len() {
            for replacement in ['é', '€', '𝟘', '\u{0}', 'a', 'Z', '-', ' '] {
                let mut chars = example.clone();
                chars[i] = replacement;
                let value: String = chars.iter().collect();
                let _ = validate(&value);
                let _ = compact(&value);
            }
        }
        // A two-byte character in place of two one-byte characters keeps the byte length the
        // same, which catches a validator that checks the length in bytes and then slices.
        for i in 0..example.len().saturating_sub(1) {
            for replacement in ['é', 'ß', 'Ñ'] {
                let mut chars = example.clone();
                chars[i] = replacement;
                chars.remove(i + 1);
                let _ = validate(&chars.iter().collect::<String>());
            }
        }
        for n in 0..40 {
            for c in ['0', '9', 'A', 'é', '€', '§'] {
                let _ = validate(&c.to_string().repeat(n));
            }
        }
    }

    /// Invariant: an `Error` displays as a fixed description and never echoes the input.
    #[test]
    fn errors_do_not_echo_input() {
        let error = validate("§571012345").unwrap_err();
        assert_eq!(error, E::Characters);
        assert!(!error.to_string().contains('§'));
        assert_eq!(
            E::Checksum.to_string(),
            "the check digit or check letter does not match"
        );
    }

    /// The worked examples, shared by the tests above.
    const WORKED: &[(&str, Result<(), Error>)] = &[
        ("9571012345", Ok(())),
        ("957101234", Err(Error::Length)),
        ("§571012345", Err(Error::Characters)),
    ];

    /// The `WORKED` table and the assertions in `worked_examples` agree.
    #[test]
    fn worked_table() {
        for (value, expected) in WORKED {
            assert_eq!(validate(value), *expected, "{value}");
        }
    }

    #[test]
    fn covers_worked_cases() {
        assert_eq!(validate("957101234"), Err(E::Length));
    }
}
