# Azimuth.Graph.DotNet

The Azimuth graph builder for .NET. It reads the code of one area and reports its units,
references, offers and facts.

The `azimuth` command line tool starts the builder when it reads the structure of an area. A person
normally does not start it.

## Install

In the repository, install it as a local tool:

```
dotnet tool install --local --create-manifest-if-needed Azimuth.Graph.DotNet --version <version>
```

The builder and the `azimuth` command line tool are released together under one version, so
`<version>` is the version of your `azimuth`.

The builder reads projects that are already restored, so run `dotnet restore` first.

## Status

Azimuth is an early alpha. Formats and commands still change between versions, so a repository
pins one exact version.

- Site: https://azimuth.sh
- Source: https://github.com/azimuth-sh/azimuth
