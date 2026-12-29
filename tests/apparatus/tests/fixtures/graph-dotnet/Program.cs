using Payouts.Api.Common;
using Payouts.Api.Database;
using Payouts.Api.Payouts;
using Payouts.Domain;
using Payouts.ServiceDefaults;

var builder = WebApplication.CreateBuilder(args);
Defaults.Apply("api");
builder.Services.AddPayouts();
builder.Services.AddDbContext<PayoutsDbContext>();
builder.Services.AddControllers();
builder.Services.Configure<PayoutOptions>(builder.Configuration.GetSection("Payouts"));
builder.Services.AddHostedService<ReminderService>();

var app = builder.Build();
app.UseMiddleware<RequestLogging>();
foreach (var endpoint in app.Services.GetServices<IEndpoint>())
{
    endpoint.Map(app);
}

var payouts = app.MapGroup("/api/payouts");
PayoutRoutes.Map(payouts);
app.MapGroup("/api/refunds").MapRefunds();
var admin = app.MapGroup("/api/admin");
admin.MapGet("/limits", ListPayouts.Handle);
app.MapGet("/api/payouts/schedule", ScheduleHandlers.Get);
app.MapControllers();
app.Run();
