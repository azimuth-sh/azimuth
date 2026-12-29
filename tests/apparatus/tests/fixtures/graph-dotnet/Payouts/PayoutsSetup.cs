using Payouts.Api.Common;

namespace Payouts.Api.Payouts;

public static class PayoutsSetup
{
    public static IServiceCollection AddPayouts(this IServiceCollection services)
    {
        services.AddScoped<ApprovePayout.Handler>();
        services.AddSingleton<IExportFormat, CsvExportFormat>();
        services.AddOptions();
        return services;
    }
}
