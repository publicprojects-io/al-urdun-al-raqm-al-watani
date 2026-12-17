/**
 * Validate the National Number of Jordan (الرقم الوطني (al-Raqm al-Waṭanī)).
 *
 * <p>Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
 * with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential.
 * No check digit is published, so only the length and digits can be checked.
 *
 * <p>Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin
 * with three digits of the year of birth and a sex digit; later numbers are sequential. No check
 * digit is published, so only the length and the digits are checked.
 *
 * <p>The rules are tried in order and the first one broken is reported:
 *
 * <ul>
 *   <li>{@link ErrorKind#CHARACTERS}: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.</li>
 *   <li>{@link ErrorKind#LENGTH}: too few or too many characters once separators are removed.</li>
 * </ul>
 *
 * <p>Nothing is repaired: a value is never trimmed to length, padded, re-cased or guessed. A
 * value that passes is well formed; it does not prove that the identifier was issued.
 *
 * <p>This package is the Java twin of the Rust crate {@code al-urdun-al-raqm-al-watani}: same rules, same error
 * kinds, same worked examples. The contract is in {@code spec/index.md}.
 */
package io.publicprojects.al_urdun_al_raqm_al_watani;
