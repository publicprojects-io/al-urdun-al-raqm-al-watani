import Foundation
import XCTest
import PublicProjectsAlUrdunAlRaqmAlWatani

final class AlUrdunAlRaqmAlWataniTests: XCTestCase {
    /// Every worked example in spec/index.md, with its documented result (nil when valid).
    let worked: [(String, ErrorKind?)] = [
        ("9571012345", nil),
        ("957101234", .length),
        ("§571012345", .characters),
    ]

    /// Asserts the result of `validate` for one value; nil means valid.
    func expect(_ value: String, _ want: ErrorKind?, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(AlUrdunAlRaqmAlWatani.validate(value), want, "validate(\(value.debugDescription))", file: file, line: line)
    }

    /// Asserts that two strings have the same UTF-8 bytes (String == would allow canonical
    /// equivalents).
    func sameBytes(_ a: String, _ b: String, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(Array(a.utf8), Array(b.utf8), "\(a.debugDescription) != \(b.debugDescription)", file: file, line: line)
    }

    func testExampleIsValidAndEveryConstructorAgrees() throws {
        expect("9571012345", nil)
        XCTAssertTrue(AlUrdunAlRaqmAlWatani.isValid("9571012345"))
        let id = try AlUrdunAlRaqmAlWatani.parse("9571012345")
        sameBytes(id.value, AlUrdunAlRaqmAlWatani.compact("9571012345"))
        sameBytes(id.value, "9571012345")
        sameBytes(id.description, id.value)
        XCTAssertEqual(AlUrdunAlRaqmAlWatani("9571012345"), id)
        XCTAssertEqual(AlUrdunAlRaqmAlWatani(id.description), id)
        XCTAssertEqual(try AlUrdunAlRaqmAlWatani.parse(AlUrdunAlRaqmAlWatani.compact("9571012345")), id, "two spellings of one identifier differ")
        XCTAssertEqual(Set([id, try AlUrdunAlRaqmAlWatani.parse(AlUrdunAlRaqmAlWatani.compact("9571012345"))]).count, 1)
        XCTAssertFalse(id < id)
        let data = try JSONEncoder().encode([id])
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        XCTAssertEqual(String(decoding: try encoder.encode([id]), as: UTF8.self), "[\"9571012345\"]")
        XCTAssertEqual(try JSONDecoder().decode([AlUrdunAlRaqmAlWatani].self, from: data), [id])
        XCTAssertThrowsError(try JSONDecoder().decode([AlUrdunAlRaqmAlWatani].self, from: Data("[\"§571012345\"]".utf8)))
    }

    func testWorkedExamples() {
        for (value, want) in worked {
            expect(value, want)
            XCTAssertEqual(AlUrdunAlRaqmAlWatani.isValid(value), want == nil, "isValid(\(value.debugDescription)) disagrees with validate")
            XCTAssertEqual(AlUrdunAlRaqmAlWatani(value) == nil, want != nil)
            do {
                let id = try AlUrdunAlRaqmAlWatani.parse(value)
                XCTAssertNil(want, "parse(\(value.debugDescription)) accepted")
                sameBytes(id.value, AlUrdunAlRaqmAlWatani.compact(value))
            } catch {
                XCTAssertEqual(error as? ErrorKind, want, "parse(\(value.debugDescription)) threw \(error)")
            }
        }
    }

    func testCompactIsIdempotent() {
        for (value, want) in worked {
            let once = AlUrdunAlRaqmAlWatani.compact(value)
            sameBytes(AlUrdunAlRaqmAlWatani.compact(once), once)
            expect(once, want)
        }
    }

    func testValidationIsTotal() {
        let scalars = Array("9571012345".unicodeScalars)
        let replacements: [Unicode.Scalar] = ["é", "€", "𝟘", "\u{0}", "a", "Z", "-", " ", "\u{301}"]
        for i in scalars.indices {
            for r in replacements {
                var copied = scalars
                copied[i] = r
                let value = String(String.UnicodeScalarView(copied))
                _ = AlUrdunAlRaqmAlWatani.validate(value)
                _ = AlUrdunAlRaqmAlWatani.compact(value)
                _ = AlUrdunAlRaqmAlWatani(value)
            }
        }
        for i in 0..<max(scalars.count - 1, 0) {
            for r in ["é", "ß", "Ñ", "𝟘", "e\u{301}", "🇬🇧"] {
                let value = String(String.UnicodeScalarView(scalars[..<i])) + r + String(String.UnicodeScalarView(scalars[(i + 2)...]))
                _ = AlUrdunAlRaqmAlWatani.validate(value)
            }
        }
        for n in 0..<40 {
            for c in ["0", "9", "A", "é", "€", "§"] {
                _ = AlUrdunAlRaqmAlWatani.validate(String(repeating: c, count: n))
            }
        }
        // Swift strings are always valid Unicode; decoding invalid UTF-8 gives U+FFFD.
        _ = AlUrdunAlRaqmAlWatani.validate(String(decoding: [0xFF, 0xFE], as: UTF8.self))
    }

    func testErrorsNameTheRuleAndNeverEchoTheInput() {
        let error = AlUrdunAlRaqmAlWatani.validate("§571012345")
        XCTAssertEqual(error, .characters)
        XCTAssertEqual(error?.description, "characters that cannot appear in this identifier")
        XCTAssertFalse(String(describing: error).contains("§"))
        XCTAssertEqual(ErrorKind.checksum.description, "the check digit or check letter does not match")
        XCTAssertEqual(ErrorKind.allCases.map(\.rawValue), ["Characters", "Length", "Checksum", "Date", "Structure"])
    }

    // Scheme-specific cases, ported from the Rust crate's tests.

    func testCoversWorkedCases() {
        expect("957101234", .length)
    }
}
