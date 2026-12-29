using System.Net.Http;
using System.Text.RegularExpressions;
using Payouts.Api.Client;
using Xunit;

namespace Payouts.Api.Tests;

public sealed class NeedsTests
{
    [Fact]
    public async Task ReadsAPayout()
    {
        await new HttpClient().GetAsync("/api/tested");
    }

    [Fact]
    public async Task ReadsAComputedRoute()
    {
        await new HttpClient().GetAsync(Environment.GetEnvironmentVariable("TESTED_ROUTE"));
    }

    [Fact]
    public async Task ReadsThroughAHelper()
    {
        await Open("/api/helped");
    }

    private static Task Open(string path) => new HttpClient().GetAsync(path);

    [Fact]
    public async Task ARowLeadsToThePayout()
    {
        var page = new Page();
        await page.GotoAsync("/payouts");
        await page.ClickAsync("text=42");
        await page.WaitForURLAsync("**/payouts/42");
    }

    [Fact]
    public async Task AClickStatesNoAddress()
    {
        var page = new Page();
        await page.GotoAsync("/limits");
        await page.ClickAsync("text=Raise");
    }

    [Fact]
    public async Task ChecksTheAddressItself()
    {
        var page = new Page();
        await page.GotoAsync("/archive");
        Assert.EndsWith("/archive/7", page.Url);
    }

    [Fact]
    public async Task WaitsWithAnotherLibrary()
    {
        await new Page().GotoAsync("/reports");
        await new OtherPage().WaitForURLAsync("/other-library");
    }

    [Fact]
    public async Task LandsOnAPath()
    {
        await new Page().WaitForPathAsync("/payouts/44");
    }

    [Fact]
    public async Task LandsOnAGlob()
    {
        await new Page().WaitForURLAsync("**/payouts/45?tab=history#top");
    }

    [Fact]
    public async Task LandsOnAPlainPattern()
    {
        await new Page().ToHaveURLAsync(new Regex("/payouts/43"));
    }

    [Fact]
    public async Task LandsOnAPatternWithAClass()
    {
        await new Page().GotoAsync("/batches");
        await new Page().ToHaveURLAsync(new Regex(@"/batches/\d+"));
    }

    [Fact]
    public async Task LandsOnAPartOfAPath()
    {
        await new Page().GotoAsync("/refunds");
        await new Page().WaitForURLAsync("**/refunds/**");
    }
}
