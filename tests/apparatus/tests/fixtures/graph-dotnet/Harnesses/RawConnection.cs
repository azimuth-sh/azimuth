using System.Net.Sockets;

namespace Payouts.Api.Harnesses;

public static class RawConnection
{
    public static void Open(string host)
    {
        var socket = new Socket(SocketType.Stream, ProtocolType.Tcp);
        socket.Connect(host, 80);
    }
}
