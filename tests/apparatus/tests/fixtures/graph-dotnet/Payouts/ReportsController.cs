using Microsoft.AspNetCore.Mvc;

namespace Payouts.Api.Payouts;

public sealed class ReportsController : ControllerBase
{
    [HttpGet("/api/reports")]
    public string Get() => "reports";
}
