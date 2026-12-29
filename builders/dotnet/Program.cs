using System.Reflection;
using Azimuth.Graph.DotNet;
using Microsoft.Build.Locator;

var version = typeof(Options).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "0.0.0";
if (args is ["--version"])
{
    Console.WriteLine(version);
    return 0;
}

var options = Options.Read(args);
if (options is null)
{
    Console.Error.WriteLine("usage: azimuth-graph-dotnet --root <repository> --profile <profile.toml>... --project-file <project.toml> --cache <folder> --area <name>");
    return 2;
}

// Registered before any MSBuild type is loaded, so the builder uses the MSBuild of the SDK that builds the code.
var instance = MSBuildLocator.RegisterDefaults();
// The folder of the SDK is named by its whole version, with the label of a preview.
var sdk = Path.GetFileName(Path.TrimEndingDirectorySeparator(instance.MSBuildPath));
try
{
    return await Builder.Run(options, version, sdk);
}
catch (BuilderFailure failure)
{
    Console.Error.WriteLine(failure.Message);
    return 1;
}
