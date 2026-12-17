/**
 * # National Number — Jordan
 *
 * Validate the National Number of Jordan (الرقم الوطني (al-Raqm al-Waṭanī)).
 *
 * Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
 * with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential.
 * No check digit is published, so only the length and digits can be checked.
 *
 * **Where to find it:** Printed on the Jordanian national identity card, the family book and the
 * passport.
 *
 * | | |
 * |---|---|
 * | Country | Jordan (الأردن (al-Urdun)), ISO 3166 code `JO` |
 * | Identifier | National Number |
 * | Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
 * | Check digit | none published; format rules only |
 *
 * ## Format
 *
 * Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
 * with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential.
 * No check digit is published, so only the length and digits can be checked.
 *
 * ## Validation rules
 *
 * Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
 * with three digits of the year of birth and a sex digit; later numbers are sequential. No check
 * digit is published, so only the length and the digits are checked.
 *
 * The rules are tried in order and the first one broken is reported:
 *
 * - `"Characters"`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
 * - `"Length"`: too few or too many characters once separators are removed.
 *
 * Nothing is repaired: a value is never trimmed to length, padded, re-cased or guessed. A value
 * that passes is well formed; it does not prove that the identifier was issued.
 *
 * ## Example
 *
 * ```js
 * import { validate, AlUrdunAlRaqmAlWatani } from "@publicprojects/al-urdun-al-raqm-al-watani-with-javascript";
 *
 * validate("9571012345"); // { valid: true }
 * AlUrdunAlRaqmAlWatani.parse("9571012345").value; // "9571012345"
 * ```
 *
 * This package is the JavaScript twin of the Rust crate `al-urdun-al-raqm-al-watani`: same rules,
 * same error
 * kinds, same worked examples. The contract is in `spec/index.md`.
 *
 * @packageDocumentation
 */

/**
 * The rule an identifier broke. The kinds are the same in every identifier package of this
 * family, and match the Rust crates' `Error` variants.
 */
export type ErrorKind = "Characters" | "Length" | "Checksum" | "Date" | "Structure";

/** The result of {@link validate}: valid, or invalid with the first rule broken. */
export type ValidationResult =
    | { readonly valid: true }
    | { readonly valid: false; readonly error: ErrorKind };

/**
 * A short lower-case description of each {@link ErrorKind}, the same text as the Rust crate's
 * `Display`. It never contains any part of the input.
 */
export declare const ERROR_MESSAGES: {
    readonly Characters: "characters that cannot appear in this identifier";
    readonly Length: "the wrong number of characters";
    readonly Checksum: "the check digit or check letter does not match";
    readonly Date: "an embedded date that is not a real calendar date";
    readonly Structure: "a structural rule of the scheme is broken";
};

/**
 * Thrown by {@link AlUrdunAlRaqmAlWatani.parse} for a value that {@link validate} rejects. Its `kind` names
 * the rule broken and its `message` is {@link ERROR_MESSAGES}`[kind]`; neither contains any
 * part of the input, so it is safe to log.
 */
export declare class IdentifierError extends Error {
    /** The rule the value broke. */
    readonly kind: ErrorKind;
    /** @param kind - The rule the value broke. */
    constructor(kind: ErrorKind);
}

/**
 * Validates a National Number (Jordan): `{ valid: true }`, or
 * `{ valid: false, error }` naming the first rule broken.
 *
 * @param value - The identifier as typed or stored, with or without separators.
 * @throws TypeError when `value` is not a string.
 *
 * @example
 * ```ts
 * validate("9571012345"); // { valid: true }
 * validate("§571012345"); // { valid: false, error: "Characters" }
 * ```
 */
export declare function validate(value: string): ValidationResult;

/**
 * True when {@link validate} accepts the identifier.
 *
 * @param value - The identifier as typed or stored.
 * @throws TypeError when `value` is not a string.
 */
export declare function isValid(value: string): boolean;

/**
 * The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
 *
 * @param value - The identifier as typed or stored.
 * @throws TypeError when `value` is not a string.
 *
 * @example
 * ```ts
 * compact("9571012345"); // "9571012345"
 * ```
 */
export declare function compact(value: string): string;

/**
 * A National Number (Jordan) that has passed {@link validate}, held in its
 * {@link compact} form. Make one with {@link AlUrdunAlRaqmAlWatani.parse} or {@link AlUrdunAlRaqmAlWatani.tryParse}.
 */
export declare class AlUrdunAlRaqmAlWatani {
    #private;
    private constructor();
    /**
     * Validates the identifier and keeps its {@link compact} form.
     *
     * @throws {@link IdentifierError} naming the first rule broken.
     * @throws TypeError when `value` is not a string.
     */
    static parse(value: string): AlUrdunAlRaqmAlWatani;
    /**
     * Like {@link AlUrdunAlRaqmAlWatani.parse}, but returns `undefined` instead of throwing for an
     * invalid value.
     *
     * @throws TypeError when `value` is not a string.
     */
    static tryParse(value: string): AlUrdunAlRaqmAlWatani | undefined;
    /** The identifier in its {@link compact} form. */
    get value(): string;
    /** True when both hold the same identifier (compared in {@link compact} form). */
    equals(other: unknown): boolean;
    /** The {@link compact} form, without separators. */
    toString(): string;
    /** The {@link compact} form, so `JSON.stringify` writes the identifier as a string. */
    toJSON(): string;
}
