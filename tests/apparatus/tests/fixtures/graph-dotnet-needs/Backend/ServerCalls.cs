using Payouts.Api.Client;

namespace Payouts.Api.Backend;

public static class ServerCalls
{
    public static void Notify(Beacon beacon)
    {
        beacon.Get("/api/server-beacon");
    }
}
