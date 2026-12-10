using System;
using System.Collections.Generic;
using System.Linq;

namespace tooleldenringnightreign2026;

public static class BuildInfo
{
    public const string Version = "rfs2-1aff81";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// k3t4-4a64
