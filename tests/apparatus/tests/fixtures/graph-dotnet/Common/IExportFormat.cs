using Payouts.Api.Domain;

namespace Payouts.Api.Common;

public interface IExportFormat
{
    string Write(Payout payout);

    string WriteAll(IEnumerable<Payout> payouts) => string.Join("\n", payouts.Select(Write));
}
