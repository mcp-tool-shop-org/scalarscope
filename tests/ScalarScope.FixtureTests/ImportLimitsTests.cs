using System.IO.Compression;
using ScalarScope.Services;
using Xunit;

namespace ScalarScope.FixtureTests;

public class ImportLimitsTests
{
    [Fact]
    public async Task ActualExpandedBytesAreLimited()
    {
        using var bytes = new MemoryStream();
        using (var gzip = new GZipStream(bytes, CompressionLevel.Fastest, true))
            gzip.Write(new byte[12]);
        bytes.Position = 0;
        using var read = new ArchiveLimits.LimitedStream(new GZipStream(bytes, CompressionMode.Decompress), 11);
        await Assert.ThrowsAsync<InvalidDataException>(() => read.CopyToAsync(Stream.Null));
    }

    [Fact]
    public void HighContrastTakesPrecedenceOverTheDefaultPalette()
    {
        using var access = new AccessibilityService();
        access.Settings = new AccessibilitySettings { HighContrastEnabled = true };
        Assert.Same(ColorPalettes.HighContrast, access.CurrentPalette);
    }

    [Fact]
    public void OutputIsOneAbsoluteArgument()
    {
        var output = Path.Combine("review files", "my clip.mp4");
        var command = ExportService.VideoCommand("ffmpeg.exe", "frame %05d.png", output, 30, "libx264");
        Assert.False(command.UseShellExecute);
        Assert.Empty(command.Arguments);
        Assert.Equal(Path.GetFullPath(output), command.ArgumentList.Last());
        Assert.Equal(1, command.ArgumentList.Count(arg => arg == Path.GetFullPath(output)));
    }
}
