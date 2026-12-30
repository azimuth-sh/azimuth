using Microsoft.Extensions.Configuration;

namespace Payouts.Client;

public sealed class PayoutsClient(HttpClient http, IConfiguration configuration)
{
    private Uri ApiUrl { get; } = configuration.GetValue<Uri>("API_URL")!;

    public Task<HttpResponseMessage> Read(int id) =>
        http.GetAsync(new Uri(ApiUrl, $"/api/payouts/{id}"));
}
