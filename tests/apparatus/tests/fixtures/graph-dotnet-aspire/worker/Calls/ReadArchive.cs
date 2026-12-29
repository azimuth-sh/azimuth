namespace Worker.Calls;

public sealed class ReadArchive(HttpClient http, IConfiguration configuration)
{
    private Uri ArchiveUrl { get; } = configuration.GetValue<Uri>("ARCHIVE_URL")!;

    public Task<HttpResponseMessage> Send() =>
        http.GetAsync(new Uri(ArchiveUrl, "/payouts/archive"));
}
