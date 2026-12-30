// Compiled into an xUnit test project by the package Azimuth.Context. It tells the harness log
// which test each request belongs to.
#nullable disable

[assembly: Azimuth.Context.Build.NameRunningTest]

namespace Azimuth.Context.Build
{
    [System.AttributeUsage(System.AttributeTargets.Assembly)]
    internal sealed class NameRunningTestAttribute : Xunit.Sdk.BeforeAfterTestAttribute
    {
        public override void Before(System.Reflection.MethodInfo methodUnderTest) =>
            Azimuth.Context.LinkRecording.Name = methodUnderTest.ReflectedType.FullName + "." + methodUnderTest.Name;

        public override void After(System.Reflection.MethodInfo methodUnderTest) =>
            Azimuth.Context.LinkRecording.Name = null;
    }
}
