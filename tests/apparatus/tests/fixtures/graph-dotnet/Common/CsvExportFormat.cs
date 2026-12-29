using Payouts.Api.Domain;

namespace Payouts.Api.Common;

public sealed class CsvExportFormat : IExportFormat
{
    public string Write(Payout payout) => $"{payout.Id},{payout.Amount}";
}
