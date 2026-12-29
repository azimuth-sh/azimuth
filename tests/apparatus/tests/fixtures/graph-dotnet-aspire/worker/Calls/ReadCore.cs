namespace Worker.Calls;

public sealed class ReadCore
{
    private readonly HttpClient http;

    public ReadCore(HttpClient http, IConfiguration configuration)
    {
        this.http = http;
        CoreUrl = configuration.GetValue<Uri>("Payouts:Core")!;
    }

    private Uri CoreUrl { get; }

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(CoreUrl, "/api/payouts/limits"));
}
