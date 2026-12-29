namespace Worker.Calls;

public sealed class ReadReport(HttpClient http, IConfiguration configuration)
{
    private Uri ReportsUrl { get; } = configuration.GetValue<Uri>("REPORTS_URL")!;

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(ReportsUrl, "/api/payouts/summary"));
}
