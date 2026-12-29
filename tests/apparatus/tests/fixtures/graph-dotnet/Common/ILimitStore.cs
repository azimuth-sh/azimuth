namespace Payouts.Api.Common;

public interface ILimitStore
{
    int Read(string account);

    void Write(string account, int limit);
}
