namespace Worker.Calls;

public sealed class ReadStatement
{
    public Task<HttpResponseMessage> Send()
    {
        var http = new HttpClient { BaseAddress = new Uri("https+http://portal") };
        return http.GetAsync("/payouts/statement");
    }
}
