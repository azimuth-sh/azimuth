using Payouts.Api.Common;

namespace Payouts.Api.Payouts;

public static class GetPayout
{
    public static IResult Handle(Guid id) => Results.Ok(new CsvExportFormat());
}
