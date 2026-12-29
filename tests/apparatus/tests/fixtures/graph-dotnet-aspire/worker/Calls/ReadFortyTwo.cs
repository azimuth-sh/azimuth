namespace Worker.Calls;

public sealed class ReadFortyTwo
{
    public Task<HttpResponseMessage> Send()
    {
        var http = new HttpClient { BaseAddress = new Uri("https+http://api") };
        return http.GetAsync("/api/payouts/42");
    }
}
