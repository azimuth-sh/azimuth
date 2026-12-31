# Azimuth.Context

The Azimuth context library for .NET. It applies the values of an Azimuth launch to a component
and gives the component's report. It opens no port.

## Install

```
dotnet add package Azimuth.Context --version <version>
```

The library is released together with the `azimuth` command line tool under one version, so
`<version>` is the version of your `azimuth`.

## Registration

The component registers its name, a condition under which applying is possible, and the mapping
of its keys. The condition is evaluated once, at start:

```csharp
var context = builder.Configuration.AddAzimuthContext(
    "payouts-api",
    () => builder.Environment.IsDevelopment(),
    map => map.Key("payouts.instant", "Payouts:Instant"));
```

When the condition holds, the library reads `AZIMUTH_CONTEXT` and applies the value of each
mapped key it names. Without the variable it applies nothing.

## Mapping

Every key the component uses is mapped by hand to its own setting. The shipped source reads and
writes a configuration path, and its value wins over the other configuration sources. A team that
keeps a flag in another store maps the key to a source of its own with `IContextSource`.

## Reporting

`context.Report()` returns the report as JSON text. For each mapped key it holds the value, the
source it came from and the time it was read. Expose it at the report path the component declares.

## The harness log

When `AZIMUTH_READS` names a folder, the library records each link that a host in the test process
serves during a test, such as an HTTP route or a gRPC method. It writes the records, with the name
of the test, into the folder's `links/`. Without the variable it records nothing.

The library learns the name of the running test from xUnit. The package compiles one file,
`NameRunningTest.cs`, into every C# project that references the package and also references
`xunit.core`. The file holds an xUnit attribute for the whole assembly, which sets the name before
each test and clears it after. A project that does not reference `xunit.core`, such as the
component itself, gets nothing. The library itself depends on no test framework.

When `AZIMUTH_READS` is set, the library also sets `PreserveExecutionContext` on each `TestServer`,
so that a request runs where the name of the test can be read.

The harness log does not yet cover three cases: a test project on xUnit v3, a project that
references the library as a project rather than as the package, and a host in the test process
that serves requests over a socket, such as Kestrel. When no test of a suite records a link,
`azimuth structure lint` says that no harness log arrived.

## Status

Azimuth is an early alpha. Formats and commands still change between versions.

- Site: https://azimuth.sh
- Source: https://github.com/azimuth-sh/azimuth
