using ScalarScope.ViewModels;

namespace ScalarScope.Services;

/// <summary>
/// Handles global keyboard shortcuts for the application.
/// Note: Full keyboard support requires platform-specific implementation.
/// This service provides the action handlers that can be wired to platform events.
/// </summary>
public class KeyboardService
{
    public static bool ShortcutsEnabled { get; set; } = UserPreferencesService.GetPlaybackShortcuts();
    private readonly VortexSessionViewModel _session;
    private readonly ExportService _exportService;

    public event Action<string>? ShortcutTriggered;

    public KeyboardService(VortexSessionViewModel session)
    {
        _session = session;
        _exportService = new ExportService();
    }

    /// <summary>
    /// Handle a key press. Returns true if handled.
    /// </summary>
    public bool HandleKeyPress(string key, bool ctrl = false, bool shift = false)
    {
        if (!ShortcutsEnabled) return false;
        // Playback controls
        if (key == "Space")
        {
            _session.Player.PlayPauseCommand.Execute(null);
            var state = _session.Player.IsPlaying ? "Playing" : "Paused";
            ShortcutTriggered?.Invoke(state);
            return true;
        }

        if (key == "Left")
        {
            // Shift+Left for fine step (0.1%), regular Left for normal step (1%)
            var stepSize = shift ? 0.001 : 0.01;
            _session.Player.JumpToTimeCommand.Execute(Math.Max(0.0, _session.Player.Time - stepSize));
            var frame = _session.Player.CurrentFrame;
            ShortcutTriggered?.Invoke($"Frame {frame}");
            return true;
        }

        if (key == "Right")
        {
            // Shift+Right for fine step (0.1%), regular Right for normal step (1%)
            var stepSize = shift ? 0.001 : 0.01;
            _session.Player.JumpToTimeCommand.Execute(Math.Min(1.0, _session.Player.Time + stepSize));
            var frame = _session.Player.CurrentFrame;
            ShortcutTriggered?.Invoke($"Frame {frame}");
            return true;
        }

        if (key == "Home")
        {
            _session.Player.JumpToTimeCommand.Execute(0.0);
            ShortcutTriggered?.Invoke("Start");
            return true;
        }

        if (key == "End")
        {
            _session.Player.JumpToTimeCommand.Execute(1.0);
            ShortcutTriggered?.Invoke("End");
            return true;
        }

        // Speed controls with visual feedback (Up/Down arrows or +/-)
        if (key == "OemPlus" || key == "Add" || key == "Up")
        {
            _session.Player.IncreaseSpeed();
            ShortcutTriggered?.Invoke(_session.Player.SpeedDisplay);
            return true;
        }

        if (key == "OemMinus" || key == "Subtract" || key == "Down")
        {
            _session.Player.DecreaseSpeed();
            ShortcutTriggered?.Invoke(_session.Player.SpeedDisplay);
            return true;
        }

        // Help shortcut (?)
        if (key == "OemQuestion")
        {
            Shell.Current.GoToAsync("//help");
            ShortcutTriggered?.Invoke("Help");
            return true;
        }

        // Reset speed to 1x
        if (key == "D0" && !ctrl)
        {
            _session.Player.SetSpeed(1.0);
            ShortcutTriggered?.Invoke("Speed: 1×");
            return true;
        }

        if ((key == "S" && !ctrl) || (key == "S" && ctrl) || (key == "E" && ctrl))
        {
            _ = ExportAndAnnounceAsync();
            return true;
        }

        // Tab navigation (1-6)
        if (key is "D1" or "D2" or "D3" or "D4" or "D5" or "D6")
        {
            var tabIndex = int.Parse(key[1..]) - 1;
            NavigateToTab(tabIndex);
            return true;
        }

        return false;
    }

    /// <summary>
    /// Success is announced only after a path comes back. A missing run is a failure.
    /// </summary>
    public static string ExportAnnouncement(bool hasRun, string? writtenPath, Exception? error)
    {
        if (error != null)
            return $"Export failed: {error.Message}";
        if (!hasRun)
            return "Export failed: no run is open.";
        if (string.IsNullOrEmpty(writtenPath))
            return "Export failed: no file was written.";
        return "Screenshot saved";
    }

    private async Task ExportAndAnnounceAsync()
    {
        string? path = null;
        Exception? error = null;
        var hasRun = _session.Run != null;
        try
        {
            if (hasRun)
                path = await QuickExportAsync();
        }
        catch (Exception ex)
        {
            error = ex;
        }

        var message = ExportAnnouncement(hasRun, path, error);
        if (message != "Screenshot saved")
            ErrorLoggingService.Instance.Log(ErrorSeverity.Warning, message, "screenshot");
        ShortcutTriggered?.Invoke(message);
    }

    private async Task<string?> QuickExportAsync()
    {
        if (_session.Run == null) return null;

        var scalarScopeExports = ExportPreferences.FolderOr(Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments), "ScalarScope Exports"));
        Directory.CreateDirectory(scalarScopeExports);

        var timestamp = DateTime.Now.ToString("yyyyMMdd_HHmmss");
        var outputPath = Path.Combine(scalarScopeExports, $"scalarscope_quick_{timestamp}.png");

        await _exportService.ExportStillAsync(_session.Run, _session.Player.Time, outputPath);
        return outputPath;
    }

    private static void NavigateToTab(int index)
    {
        var routes = new[] { "overview", "trajectory", "scalars", "geometry", "compare", "failures" };
        if (index >= 0 && index < routes.Length)
        {
            Shell.Current.GoToAsync($"//{routes[index]}");
        }
    }

    private static string GetSpeedLabel(int speedIndex) => speedIndex switch
    {
        0 => "0.25x",
        1 => "0.5x",
        2 => "1x",
        3 => "2x",
        4 => "4x",
        _ => "1x"
    };
}
