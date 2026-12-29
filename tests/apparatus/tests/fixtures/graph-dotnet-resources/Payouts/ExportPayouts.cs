namespace Payouts.Api.Payouts;

public static class ExportPayouts
{
    public sealed class Handler(IConfiguration configuration)
    {
        public string? Limits() => configuration.GetSection("Payouts__Limits").Value;
    }
}
