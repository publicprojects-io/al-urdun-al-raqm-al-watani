// The README's code examples, run as tests so that the README cannot drift from the code.
// Generated from the same snippets as the README.
using System.Linq;
using Xunit;

namespace PublicProjects.Tests;

public class AlUrdunAlRaqmAlWataniReadmeTests
{
    /// <summary>README: 1. Validate what the user typed</summary>
    [Fact]
    public void Tutorial1()
    {
        var typed = "9571012345";
        if (AlUrdunAlRaqmAlWatani.Validate(typed) is null)
        {
            // Accept the value.
        }
        Assert.True(AlUrdunAlRaqmAlWatani.IsValid(typed));
    }

    /// <summary>README: 2. Tell the user what is wrong</summary>
    [Fact]
    public void Tutorial2()
    {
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
    }

    /// <summary>README: 3. Keep the validated value</summary>
    [Fact]
    public void Tutorial3()
    {
        static string Record(AlUrdunAlRaqmAlWatani id) => $"stored {id.Value.Length} characters";

        var id = AlUrdunAlRaqmAlWatani.Parse("9571012345");
        Assert.Equal("9571012345", id.Value);
        Assert.Equal("stored 10 characters", Record(id));
    }

    /// <summary>README: 4. Normalize before storing</summary>
    [Fact]
    public void Tutorial4()
    {
        Assert.Equal("9571012345", AlUrdunAlRaqmAlWatani.Compact("9571012345"));
    }

    /// <summary>README: 5. Check many values at once</summary>
    [Fact]
    public void Tutorial5()
    {
        string[] inputs = ["9571012345", "\u00a7571012345", ""];
        var accepted = inputs.Where(AlUrdunAlRaqmAlWatani.IsValid).ToArray();
        Assert.Equal(new[] { "9571012345" }, accepted);

        var problems = inputs.Select(AlUrdunAlRaqmAlWatani.Validate).Where(error => error is not null).ToArray();
        Assert.Equal(2, problems.Length);
    }

    /// <summary>README: 6. Catch an invalid value</summary>
    [Fact]
    public void Tutorial6()
    {
        var thrown = Assert.Throws<AlUrdunAlRaqmAlWataniException>(() => AlUrdunAlRaqmAlWatani.Parse("\u00a7571012345"));
        Assert.Equal(AlUrdunAlRaqmAlWataniError.Characters, thrown.Error);
        Assert.False(AlUrdunAlRaqmAlWatani.TryParse("\u00a7571012345", out _));
    }
}
