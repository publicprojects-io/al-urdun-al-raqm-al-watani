<?php

// The README's code examples, run as tests (with checked output) so that the README cannot drift
// from the code. Generated from the same snippets as the README.

declare(strict_types=1);

namespace PublicProjects\AlUrdunAlRaqmAlWatani\Tests;

use PHPUnit\Framework\TestCase;
use PublicProjects\AlUrdunAlRaqmAlWatani\ErrorKind;
use PublicProjects\AlUrdunAlRaqmAlWatani\IdentifierException;
use PublicProjects\AlUrdunAlRaqmAlWatani\AlUrdunAlRaqmAlWatani;

final class ReadmeTest extends TestCase
{
    /**
     * README: 1. Validate what the user typed
     */
    public function testTutorial1(): void
    {
        $this->expectOutputString("accepted\u{a}");

        $typed = '9571012345';
        if (AlUrdunAlRaqmAlWatani::validate($typed) === null) {
            // Accept the value.
            echo "accepted\n";
        }
    }

    /**
     * README: 2. Tell the user what is wrong
     */
    public function testTutorial2(): void
    {
        $this->expectOutputString("This number contains characters that are not allowed.\u{a}");

        $message = fn (ErrorKind $error): string => match ($error) {
            ErrorKind::Characters => 'This number contains characters that are not allowed.',
            ErrorKind::Length => 'This number has the wrong number of characters.',
            ErrorKind::Checksum => 'This number looks mistyped: its check digit does not match.',
            ErrorKind::Date => 'The date of birth in this number is not a real date.',
            ErrorKind::Structure => 'This number does not follow the issuing rules.',
        };

        $error = AlUrdunAlRaqmAlWatani::validate('§571012345');
        if ($error !== null) {
            echo $message($error), "\n";
        }
    }

    /**
     * README: 3. Keep the validated value
     */
    public function testTutorial3(): void
    {
        $this->expectOutputString("9571012345\u{a}stored 10 characters\u{a}");

        $id = AlUrdunAlRaqmAlWatani::parse('9571012345');
        echo $id, "\n";
        echo 'stored ', strlen($id->value()), " characters\n";
    }

    /**
     * README: 4. Normalize before storing
     */
    public function testTutorial4(): void
    {
        $this->expectOutputString("9571012345\u{a}");

        echo AlUrdunAlRaqmAlWatani::compact('9571012345'), "\n";
    }

    /**
     * README: 5. Check many values at once
     */
    public function testTutorial5(): void
    {
        $this->expectOutputString("1 2\u{a}");

        $inputs = ['9571012345', '§571012345', ''];
        $accepted = array_values(array_filter($inputs, AlUrdunAlRaqmAlWatani::isValid(...)));
        $problems = count($inputs) - count($accepted);
        echo count($accepted), ' ', $problems, "\n";
    }

    /**
     * README: 6. Catch an invalid value
     */
    public function testTutorial6(): void
    {
        $this->expectOutputString("Characters\u{a}characters that cannot appear in this identifier\u{a}null\u{a}");

        try {
            AlUrdunAlRaqmAlWatani::parse('§571012345');
        } catch (IdentifierException $e) {
            echo $e->kind()->name, "\n";
            echo $e->getMessage(), "\n";
        }
        echo AlUrdunAlRaqmAlWatani::tryParse('§571012345') === null ? 'null' : 'parsed', "\n";
    }
}
