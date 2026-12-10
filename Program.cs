using System;
using System.Collections.Generic;
using System.Linq;

namespace tooleldenringnightreign2026;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "rfs2-1aff81";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// zr7a-2ef0
