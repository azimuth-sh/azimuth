namespace Worker.Calls;

public sealed class ReadReceipt
{
    public Task<HttpResponseMessage> Send()
    {
        var http = new HttpClient { BaseAddress = new Uri("http://api") };
        return http.GetAsync("/api/payouts/7/receipt");
    }
}
