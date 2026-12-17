import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { AlUrdunAlRaqmAlWatani, compact, ERROR_MESSAGES, IdentifierError, isValid, validate } from "../src/index.js";

/** @typedef {import("../src/index.js").ValidationResult} ValidationResult */

/**
 * Every worked example in spec/index.md, with its documented result.
 *
 * @type {ReadonlyArray<readonly [string, ValidationResult]>}
 */
const WORKED = [
    ["9571012345", { valid: true }],
    ["957101234", { valid: false, error: "Length" }],
    ["§571012345", { valid: false, error: "Characters" }],
];

describe("@publicprojects/al-urdun-al-raqm-al-watani-with-javascript", () => {
    test("the documented example is valid, and every constructor agrees with validate", () => {
        assert.deepEqual(validate("9571012345"), { valid: true });
        assert.equal(isValid("9571012345"), true);
        const id = AlUrdunAlRaqmAlWatani.parse("9571012345");
        assert.equal(id.value, compact("9571012345"));
        assert.equal(id.value, "9571012345");
        assert.equal(String(id), id.value);
        assert.equal(JSON.parse(JSON.stringify(id)), id.value);
        assert.equal(AlUrdunAlRaqmAlWatani.tryParse("9571012345")?.equals(id), true);
        assert.equal(AlUrdunAlRaqmAlWatani.parse(compact("9571012345")).equals(id), true);
        assert.equal(id.equals(null), false);
        assert.equal(id.equals(undefined), false);
        assert.equal(id.equals(id.value), false);
        assert.equal(id.equals({}), false);
    });

    for (const [value, expected] of WORKED) {
        test(`worked example ${JSON.stringify(value)}`, () => {
            assert.deepEqual(validate(value), expected);
            assert.equal(isValid(value), expected.valid);
            if (expected.valid) {
                assert.equal(AlUrdunAlRaqmAlWatani.parse(value).value, compact(value));
            } else {
                assert.throws(() => AlUrdunAlRaqmAlWatani.parse(value), { name: "IdentifierError", kind: expected.error });
                assert.equal(AlUrdunAlRaqmAlWatani.tryParse(value), undefined);
            }
        });
    }

    test("compact is idempotent, and validating a value or its compact form agrees", () => {
        for (const [value] of WORKED) {
            const once = compact(value);
            assert.equal(compact(once), once);
            assert.deepEqual(validate(once), validate(value));
        }
    });

    test("validation is total: no string throws", () => {
        const example = [..."9571012345"];
        for (let i = 0; i < example.length; i++) {
            for (const replacement of ["é", "€", "𝟘", "\u0000", "a", "Z", "-", " "]) {
                const chars = [...example];
                chars[i] = replacement;
                assert.doesNotThrow(() => validate(chars.join("")));
                assert.doesNotThrow(() => compact(chars.join("")));
            }
        }
        for (let i = 0; i + 1 < example.length; i++) {
            for (const replacement of ["é", "ß", "Ñ", "𝟘"]) {
                const chars = [...example];
                chars.splice(i, 2, replacement);
                assert.doesNotThrow(() => validate(chars.join("")));
            }
        }
        for (let n = 0; n < 40; n++) {
            for (const c of ["0", "9", "A", "é", "€", "§"]) {
                assert.doesNotThrow(() => validate(c.repeat(n)));
            }
        }
        // A lone surrogate is a JavaScript string too.
        assert.doesNotThrow(() => validate("\ud800" + "9571012345"));
    });

    test("errors name the rule and never echo the input", () => {
        assert.deepEqual(validate("§571012345"), { valid: false, error: "Characters" });
        assert.throws(() => AlUrdunAlRaqmAlWatani.parse("§571012345"), IdentifierError);
        try {
            AlUrdunAlRaqmAlWatani.parse("§571012345");
            assert.fail("expected an IdentifierError");
        } catch (error) {
            assert.ok(error instanceof IdentifierError);
            assert.equal(error.kind, "Characters");
            assert.equal(error.message, ERROR_MESSAGES.Characters);
            assert.equal(error.message.includes("§"), false);
        }
        assert.equal(AlUrdunAlRaqmAlWatani.tryParse("§571012345"), undefined);
        assert.equal(ERROR_MESSAGES.Checksum, "the check digit or check letter does not match");
        assert.equal(Object.isFrozen(ERROR_MESSAGES), true);
    });

    test("a value that is not a string is a programming error", () => {
        // @ts-expect-error: a number is not a string.
        assert.throws(() => validate(42), { name: "TypeError", message: /^validate:/ });
        // @ts-expect-error: a number is not a string.
        assert.throws(() => isValid(42), { name: "TypeError", message: /^isValid:/ });
        // @ts-expect-error: null is not a string.
        assert.throws(() => compact(null), { name: "TypeError", message: /^compact:/ });
        // @ts-expect-error: undefined is not a string.
        assert.throws(() => AlUrdunAlRaqmAlWatani.parse(undefined), { name: "TypeError", message: /^AlUrdunAlRaqmAlWatani\.parse:/ });
        // @ts-expect-error: undefined is not a string.
        assert.throws(() => AlUrdunAlRaqmAlWatani.tryParse(undefined), { name: "TypeError", message: /^AlUrdunAlRaqmAlWatani\.tryParse:/ });
    });

    test("the constructor is private", () => {
        // @ts-expect-error: the constructor is private.
        assert.throws(() => new AlUrdunAlRaqmAlWatani(Symbol("AlUrdunAlRaqmAlWatani"), "9571012345"), TypeError);
    });
});

describe("@publicprojects/al-urdun-al-raqm-al-watani-with-javascript: scheme-specific cases", () => {
    test("covers worked cases", () => {
        assert.deepEqual(validate("957101234"), { valid: false, error: "Length" });
    });
});
