var builder = DistributedApplication.CreateBuilder(args);

var api = builder.AddProject<Projects.Api>("api");
var portal = builder.AddProject<Projects.Site>("portal");

builder.AddProject<Projects.Worker>("worker")
    .WithEnvironment("API_URL", api.GetEndpoint("http"))
    .WithEnvironment("WEBSITE_URL", portal.GetEndpoint("http"))
    .WithEnvironment("Payouts__Core", api.GetEndpoint("http"))
    .WithEnvironment("LEDGER_URL", api.GetEndpoint("http"))
    .WithEnvironment("ARCHIVE_URL", api.GetEndpoint("http"))
    .WithReference(api)
    .WithReference(portal);

portal.WithEnvironment("REPORTS_URL", api.GetEndpoint("http"));

builder.Build().Run();
