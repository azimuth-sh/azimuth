namespace Worker.Calls;

public sealed class ReadHistory(HttpClient http, IConfiguration configuration)
{
    private Uri WebsiteUrl { get; } = configuration.GetValue<Uri>("WEBSITE_URL")!;

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(WebsiteUrl, "/payouts/history"));
}
