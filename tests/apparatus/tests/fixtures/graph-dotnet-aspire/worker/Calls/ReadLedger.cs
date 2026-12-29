namespace Worker.Calls;

public sealed class ReadLedger(HttpClient http)
{
    private Uri LedgerUrl { get; } = new(Environment.GetEnvironmentVariable("LEDGER_URL")!);

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(LedgerUrl, "/api/payouts/ledger"));
}
