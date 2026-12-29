namespace Payouts.Api.Payouts;

public static class ReadSetting
{
    public sealed class Handler(IConfiguration configuration)
    {
        public string? Named(string key) => configuration.GetValue<string>(key);

        public string? Fallback() => configuration.GetValue<string>("Payouts:Fallback");
    }
}
