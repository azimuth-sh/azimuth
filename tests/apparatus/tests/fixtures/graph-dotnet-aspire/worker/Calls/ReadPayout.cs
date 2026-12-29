namespace Worker.Calls;

public sealed class ReadPayout(HttpClient http, IConfiguration configuration)
{
    private Uri ApiUrl { get; } = configuration.GetValue<Uri>("API_URL")!;

    public Task<HttpResponseMessage> Send(int id) =>
        http.GetAsync(new Uri(ApiUrl, $"/api/payouts/{id}"));
}
