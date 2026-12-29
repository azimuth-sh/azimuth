namespace Payouts.Api.Common;

public sealed class RequestLogging(RequestDelegate next)
{
    public Task InvokeAsync(HttpContext context) => next(context);
}
