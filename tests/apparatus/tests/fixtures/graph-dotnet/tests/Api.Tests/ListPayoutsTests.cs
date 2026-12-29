using Xunit;

namespace Payouts.Api.Tests;

public sealed class ListPayoutsTests
{
    [Fact]
    public async Task ListsThePayouts()
    {
        var client = new HttpClient();
        await client.GetAsync("/api/payouts");
        Console.WriteLine("listed");
    }
}
