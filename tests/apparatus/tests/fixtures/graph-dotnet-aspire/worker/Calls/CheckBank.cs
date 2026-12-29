namespace Worker.Calls;

public sealed class CheckBank(HttpClient http, IConfiguration configuration)
{
    private Uri BankUrl { get; } = configuration.GetValue<Uri>("BANK_URL")!;

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(BankUrl, "/transfers/status"));
}
