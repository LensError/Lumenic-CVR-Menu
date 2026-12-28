using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;
using ABI_RC.Core.InteractionSystem;
using ABI_RC.Core.Savior;
using ABI_RC.Systems.FaceTracking;
using ABI_RC.Systems.UI;
using HarmonyLib;
using MelonLoader;
using UnityEngine;

namespace LumenicMenu.Bridge;

/// <summary>
/// Phase 3D bridge exposing ALL ChilloutVR settings dynamically from CVRSettings._settings,
/// enriched at runtime with official labels, data-tooltip descriptions, slider bounds, and
/// dropdown choices parsed directly from ChilloutVR's CVRTest/index.html.
/// </summary>
internal static class SettingsBridge
{
    private static readonly FieldInfo SettingsDictField =
        AccessTools.Field(typeof(CVRSettings), "_settings");
    private static readonly FieldInfo EyeTrackingModulesField =
        AccessTools.Field(typeof(FaceTrackingManager), "_eyeTrackingModules");
    private static readonly FieldInfo MouthTrackingModulesField =
        AccessTools.Field(typeof(FaceTrackingManager), "_mouthTrackingModules");

    private sealed class OgSettingMeta
    {
        public string Label = string.Empty;
        public string Tooltip = string.Empty;
        public string Category = string.Empty;
        public string SubTab = string.Empty;
        public string Group = string.Empty;
        public int Order = int.MaxValue;
        public bool HasRange;
        public int Min;
        public int Max;
        public bool HasFloatRange;
        public float FloatMin;
        public float FloatMax;
        public (string Val, string Label)[] Choices;
    }

    private static bool _ogLoaded;
    private static readonly Dictionary<string, OgSettingMeta> OgMeta =
        new Dictionary<string, OgSettingMeta>(StringComparer.Ordinal);
    private static readonly Dictionary<string, (string Val, string Label)[]> DynamicDropdowns =
        new Dictionary<string, (string Val, string Label)[]>(StringComparer.Ordinal);

    private static readonly TimeSpan RegexTimeout = TimeSpan.FromSeconds(2);

    private static readonly Regex HtmlCommentRegex = new Regex(
        @"<!--.*?-->",
        RegexOptions.Singleline | RegexOptions.Compiled,
        RegexTimeout);

    private static readonly Regex TokenRegex = new Regex(
        @"<div\s+id=""settings-(?<cat>[a-zA-Z0-9_-]+)""\s+class=""settings-categorie""|" +
        @"<div[^>]*\bid=""(?<subtab>avatar-filter-tab|prop-filter-tab)""[^>]*>|" +
        @"<div\s+class=""subcategory-name""[^>]*>(?<subcat>[^<]*)</div>|" +
        @"<div\s+class=""option-caption""(?<capAttrs>(?:""[^""]*""|'[^']*'|[^>""'])*)>(?<capText>[^<]*)</div>\s*<div\s+class=""option-input""[^>]*>\s*<div\s+(?<inpAttrs>(?:""[^""]*""|'[^']*'|[^>""'])*)>",
        RegexOptions.Singleline | RegexOptions.IgnoreCase | RegexOptions.Compiled,
        RegexTimeout);

    private static readonly Regex WhitespaceRegex = new Regex(@"\s+", RegexOptions.Compiled, RegexTimeout);

    private static readonly Regex AttrRegex = new Regex(
        @"(?<name>[a-zA-Z0-9_-]+)\s*=\s*""(?<val>[^""]*)""",
        RegexOptions.Singleline | RegexOptions.Compiled,
        RegexTimeout);

    private static string MapOgCategory(string ogCat)
    {
        return (ogCat ?? string.Empty).ToLowerInvariant() switch
        {
            "graphics" => "graphics",
            "audio" => "audio",
            "ui" => "general",
            "input" => "controls",
            "filter" => "safety",
            "interaction" => "interactions",
            "implementation" => "implementation",
            "ik" => "ik",
            "cache" => "cache",
            "experimental" => "experimental",
            _ => "general"
        };
    }

    public static void UpdateDynamicDropdown(string key, List<UiKeyValue> items)
    {
        if (string.IsNullOrWhiteSpace(key) || items == null)
            return;

        var list = new List<(string, string)>(items.Count);
        foreach (var kv in items)
        {
            string v = kv.key ?? string.Empty;
            string l = string.IsNullOrWhiteSpace(kv.value) ? (string.IsNullOrEmpty(v) ? "Default" : v) : kv.value;
            list.Add((v, l));
        }
        if (list.Count > 0)
        {
            DynamicDropdowns[key] = list.ToArray();
            InvalidateCache();
            LumenicMenuMod.Instance?.MarkStateDirty(StateDomain.Settings);
        }
    }

    public static void InvalidateFaceTrackingChoices()
    {
        DynamicDropdowns.Remove(FaceTrackingManager.EyeModuleSettingName);
        DynamicDropdowns.Remove(FaceTrackingManager.MouthModuleSettingName);
        InvalidateCache();
        LumenicMenuMod.Instance?.MarkStateDirty(StateDomain.Settings);
    }

    private static (string Val, string Label)[] GetFaceTrackingChoices<T>(
        FieldInfo field,
        Func<T, (string ShortName, string Name)> selector)
        where T : class
    {
        try
        {
            var mgr = FaceTrackingManager.Instance;
            if (mgr == null || field == null)
                return null;

            if (field.GetValue(mgr) is not List<T> modules || modules.Count == 0)
                return null;

            var list = new List<(string, string)>(modules.Count + 1)
            {
                (FaceTrackingManager.NoModuleValue, FaceTrackingManager.NoModuleValue)
            };
            foreach (var module in modules)
            {
                if (module == null)
                    continue;
                var (shortName, name) = selector(module);
                if (string.IsNullOrWhiteSpace(shortName))
                    continue;
                list.Add((shortName, string.IsNullOrWhiteSpace(name) ? shortName : name));
            }
            return list.Count > 1 ? list.ToArray() : null;
        }
        catch
        {
            return null;
        }
    }

    private static (string Val, string Label)[] GetDynamicChoices(string key)
    {
        if (key == FaceTrackingManager.EyeModuleSettingName)
        {
            var eyeChoices = GetFaceTrackingChoices<IEyeTrackingModule>(
                EyeTrackingModulesField,
                m => (m.GetModuleShortName(), m.GetModuleName()));
            if (eyeChoices != null)
                return eyeChoices;
        }
        else if (key == FaceTrackingManager.MouthModuleSettingName)
        {
            var mouthChoices = GetFaceTrackingChoices<IMouthTrackingModule>(
                MouthTrackingModulesField,
                m => (m.GetModuleShortName(), m.GetModuleName()));
            if (mouthChoices != null)
                return mouthChoices;
        }

        if (DynamicDropdowns.TryGetValue(key, out var cached) && cached != null && cached.Length > 0)
            return cached;

        if (key == "AudioInputDevice")
        {
            var list = new List<(string, string)> { (string.Empty, "Default System Device") };
            try
            {
                string[] devs = Microphone.devices;
                if (devs != null)
                {
                    foreach (string d in devs)
                    {
                        if (!string.IsNullOrWhiteSpace(d))
                            list.Add((d, d));
                    }
                }
            }
            catch { }
            return list.ToArray();
        }

        if (key == "GraphicsTransition")
        {
            try
            {
                var transitions = WorldTransitionSystem.Instance?.transitions;
                if (transitions != null && transitions.Count > 0)
                {
                    var list = new List<(string, string)>(transitions.Count);
                    foreach (var t in transitions)
                    {
                        if (t != null && !string.IsNullOrEmpty(t.id))
                            list.Add((t.id, string.IsNullOrWhiteSpace(t.name) ? t.id : t.name));
                    }
                    if (list.Count > 0)
                        return list.ToArray();
                }
            }
            catch { }
        }

        return null;
    }

    private static void EnsureOgMetadataLoaded()
    {
        if (_ogLoaded)
            return;
        _ogLoaded = true;

        try
        {
            string htmlPath = Path.Combine(
                MetaPort.APPLICATION_STREAMINGASSETPATH,
                "Cohtml", "UIResources", "CVRTest", "index.html");
            if (!File.Exists(htmlPath))
                return;

            string html = HtmlCommentRegex.Replace(File.ReadAllText(htmlPath, Encoding.UTF8), string.Empty);
            string curCat = string.Empty;
            string curSubTab = string.Empty;
            string curGroup = string.Empty;
            int order = 0;

            foreach (Match m in TokenRegex.Matches(html))
            {
                if (m.Groups["cat"].Success)
                {
                    curCat = MapOgCategory(m.Groups["cat"].Value);
                    curSubTab = string.Empty;
                    curGroup = string.Empty;
                    continue;
                }
                if (m.Groups["subtab"].Success)
                {
                    curSubTab = string.Equals(m.Groups["subtab"].Value, "prop-filter-tab", StringComparison.OrdinalIgnoreCase)
                        ? "props"
                        : "avatars";
                    curGroup = string.Empty;
                    continue;
                }
                if (m.Groups["subcat"].Success)
                {
                    curGroup = WhitespaceRegex.Replace(DecodeHtml(m.Groups["subcat"].Value), " ").Trim();
                    continue;
                }

                string capAttrs = m.Groups["capAttrs"].Value;
                string capText = WhitespaceRegex.Replace(DecodeHtml(m.Groups["capText"].Value), " ").Trim();
                if (capText.Length > 48)
                    capText = string.Empty;
                string inpAttrs = m.Groups["inpAttrs"].Value;

                string id = GetAttr(inpAttrs, "id");
                if (string.IsNullOrWhiteSpace(id))
                    continue;

                var meta = new OgSettingMeta
                {
                    Label = capText,
                    Tooltip = DecodeHtml(GetAttr(capAttrs, "data-tooltip")).Trim(),
                    Category = curCat,
                    SubTab = curSubTab,
                    Group = curGroup,
                    Order = order++
                };

                string minStr = GetAttr(inpAttrs, "data-min");
                string maxStr = GetAttr(inpAttrs, "data-max");
                if (int.TryParse(minStr, NumberStyles.Integer, CultureInfo.InvariantCulture, out int minV)
                    && int.TryParse(maxStr, NumberStyles.Integer, CultureInfo.InvariantCulture, out int maxV)
                    && maxV > minV)
                {
                    meta.HasRange = true;
                    meta.Min = minV;
                    meta.Max = maxV;
                    meta.HasFloatRange = true;
                    meta.FloatMin = minV;
                    meta.FloatMax = maxV;
                }
                else if (float.TryParse(minStr, NumberStyles.Float, CultureInfo.InvariantCulture, out float fMinV)
                    && float.TryParse(maxStr, NumberStyles.Float, CultureInfo.InvariantCulture, out float fMaxV)
                    && fMaxV > fMinV)
                {
                    meta.HasFloatRange = true;
                    meta.FloatMin = fMinV;
                    meta.FloatMax = fMaxV;
                }

                string optsStr = GetAttr(inpAttrs, "data-options");
                if (!string.IsNullOrWhiteSpace(optsStr))
                {
                    var pairs = new List<(string, string)>();
                    foreach (string part in optsStr.Split(','))
                    {
                        int colon = part.IndexOf(':');
                        if (colon > 0)
                        {
                            string v = part.Substring(0, colon).Trim();
                            string l = DecodeHtml(part.Substring(colon + 1)).Trim();
                            if (!string.IsNullOrEmpty(v) && !string.IsNullOrEmpty(l))
                                pairs.Add((v, l));
                        }
                    }
                    if (pairs.Count >= 2)
                        meta.Choices = pairs.ToArray();
                }

                OgMeta[id] = meta;
            }
            MelonLogger.Msg($"[LumenicMenu] Parsed {OgMeta.Count} official CVR setting tooltips/groups from CVRTest/index.html.");
        }
        catch (Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] Failed to parse OG CVR settings metadata: {ex.Message}");
        }
    }

    private static string GetAttr(string attrs, string name)
    {
        foreach (Match m in AttrRegex.Matches(attrs))
        {
            if (string.Equals(m.Groups["name"].Value, name, StringComparison.OrdinalIgnoreCase))
                return m.Groups["val"].Value;
        }
        return string.Empty;
    }

    private static List<object> _cachedItems;

    public static void InvalidateCache()
    {
        _cachedItems = null;
    }

    private static string DecodeHtml(string s)
    {
        if (string.IsNullOrEmpty(s)) return string.Empty;
        return s
            .Replace("<br />", "\n")
            .Replace("<br/>", "\n")
            .Replace("<br>", "\n")
            .Replace("<BR>", "\n")
            .Replace("<b>", "")
            .Replace("</b>", "")
            .Replace("<i>", "")
            .Replace("</i>", "")
            .Replace("&nbsp;", " ")
            .Replace("&nbsp", " ")
            .Replace("&#160;", " ")
            .Replace("&#xA0;", " ")
            .Replace("&#xa0;", " ")
            .Replace("&#10;", "\n")
            .Replace("&#13;", "")
            .Replace("&quot;", "\"")
            .Replace("&apos;", "'")
            .Replace("&#39;", "'")
            .Replace("&lt;", "<")
            .Replace("&gt;", ">")
            .Replace("&amp;", "&");
    }

    private sealed class SliderSpec
    {
        public int Min;
        public int Max;
        public string Unit;
    }

    private static readonly Dictionary<string, SliderSpec> IntSliders = new Dictionary<string, SliderSpec>(StringComparer.Ordinal)
    {
        ["AudioWorldBGM"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["AudioMasterLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioPlayerVoiceLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioWorldSFXLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioAvatarLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioPropLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioUiLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioVideoPlayerLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioChatBoxLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioTTSLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioLocalTTSLevel"] = new SliderSpec { Min = 0, Max = 150, Unit = "%" },
        ["AudioInputVolume"] = new SliderSpec { Min = 0, Max = 200, Unit = "%" },
        ["AudioInputSensitivity"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["AudioMutedSpeechSensitivity"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["AudioPlayerVoiceAttenuationDistanceFalloff"] = new SliderSpec { Min = 1, Max = 50, Unit = "m" },
        ["AudioPlayerVoiceAttenuationEarAngle"] = new SliderSpec { Min = 0, Max = 180, Unit = "deg" },
        ["GraphicsFramerateTarget"] = new SliderSpec { Min = 30, Max = 240, Unit = "FPS" },
        ["GraphicsMenuFramerateTarget"] = new SliderSpec { Min = 30, Max = 144, Unit = "FPS" },
        ["GraphicsDesktopFOV"] = new SliderSpec { Min = 60, Max = 110, Unit = "deg" },
        ["GraphicsUIScale"] = new SliderSpec { Min = 50, Max = 150, Unit = "%" },
        ["GraphicsUIOpacity"] = new SliderSpec { Min = 50, Max = 100, Unit = "%" },
        ["GeneralPlayerHeight"] = new SliderSpec { Min = 100, Max = 250, Unit = "cm" },
        ["GeneralPortalSafeDistance"] = new SliderSpec { Min = 0, Max = 300, Unit = "cm" },
        ["GeneralMinimumMenuTilt"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["HUDCustomizationOpacity"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["ChatBoxBubbleOpacity"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["ChatBoxBubbleSize"] = new SliderSpec { Min = 50, Max = 200, Unit = "%" },
        ["ControlTurnSpeed"] = new SliderSpec { Min = 10, Max = 100, Unit = "" },
        ["ControlMouseSensitivity"] = new SliderSpec { Min = 1, Max = 50, Unit = "" },
        ["ControlGamepadSensitivityX"] = new SliderSpec { Min = 5, Max = 100, Unit = "" },
        ["ControlGamepadSensitivityY"] = new SliderSpec { Min = 5, Max = 100, Unit = "" },
        ["ControlIndexGripStrength"] = new SliderSpec { Min = 10, Max = 100, Unit = "%" },
        ["ControlDeadZoneLeft"] = new SliderSpec { Min = 0, Max = 50, Unit = "%" },
        ["ControlDeadZoneRight"] = new SliderSpec { Min = 0, Max = 50, Unit = "%" },
        ["HapticTouchStrength"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["HapticTouchMinVibration"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["ImplementationFaceTrackingMouthStrength"] = new SliderSpec { Min = 0, Max = 200, Unit = "%" },
        ["ImplementationFaceTrackingGazeSmoothness"] = new SliderSpec { Min = 0, Max = 20, Unit = "" },
        ["IKDesktopBodyLeanWeight"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["IKDesktopBodyHeadingLimit"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["IKDesktopPelvisHeadingWeight"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["IKDesktopChestHeadingWeight"] = new SliderSpec { Min = 0, Max = 100, Unit = "%" },
        ["IKSpineRelaxIterations"] = new SliderSpec { Min = 1, Max = 30, Unit = "" },
        ["IKMaxSpineAngleFwd"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["IKMaxSpineAngleBack"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["IKMaxNeckAngleFwd"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["IKMaxNeckAngleBack"] = new SliderSpec { Min = 0, Max = 90, Unit = "deg" },
        ["IKStraightSpineAngle"] = new SliderSpec { Min = 0, Max = 60, Unit = "deg" },
        ["ContentFilterBlockAvatarsAtDistanceDistance"] = new SliderSpec { Min = 1, Max = 100, Unit = "m" },
        ["ContentFilterBlockAvatarsMaximumLimit"] = new SliderSpec { Min = 1, Max = 100, Unit = "" },
        ["ContentFilterBlockPropsAtDistanceDistance"] = new SliderSpec { Min = 1, Max = 100, Unit = "m" },
        ["ExperimentalMaxConcurrentDownloads"] = new SliderSpec { Min = 1, Max = 10, Unit = "" }
    };

    private static readonly HashSet<string> LegacyAudioVolumeKeys = new HashSet<string>(StringComparer.Ordinal)
    {
        "AudioMaster",
        "AudioPlayerVoice",
        "AudioWorldSFX",
        "AudioAvatar",
        "AudioUi",
        "AudioProp",
        "AudioVideoPlayer",
        "AudioChatBox",
        "AudioTTSVolume",
        "AudioLocalTTSVolume"
    };

    private struct FloatSliderSpec { public float Min; public float Max; public string Unit; }

    private static readonly Dictionary<string, FloatSliderSpec> FloatSliders = new Dictionary<string, FloatSliderSpec>(StringComparer.Ordinal)
    {
        ["GraphicsUIOpacity"] = new FloatSliderSpec { Min = 50f, Max = 100f, Unit = "%" },
        ["HUDCustomizationVRVignetteStrength"] = new FloatSliderSpec { Min = 0f, Max = 100f, Unit = "%" },
        ["HUDCustomizationShardTimeoutMinutes"] = new FloatSliderSpec { Min = 1f, Max = 60f, Unit = "min" },
        ["GravityRotationInterval"] = new FloatSliderSpec { Min = 0.1f, Max = 5f, Unit = "s" },
        ["PersonalPenVisibilityRadius"] = new FloatSliderSpec { Min = 1f, Max = 100f, Unit = "m" },
        ["IKTrackingSmoothing"] = new FloatSliderSpec { Min = 0f, Max = 10f, Unit = "" },
        ["ExperimentalOpenXRHandsPressThreshold"] = new FloatSliderSpec { Min = 0.1f, Max = 1f, Unit = "" },
        ["ExperimentalProximityGrabRadiusScale"] = new FloatSliderSpec { Min = 0.05f, Max = 1f, Unit = "" },
        ["GeneralUIPrimaryColourMaxLuma"] = new FloatSliderSpec { Min = 0f, Max = 100f, Unit = "%" },
        ["SelfPortraitOpacity"] = new FloatSliderSpec { Min = 0f, Max = 100f, Unit = "%" },
        ["SelfPortraitCameraDistance"] = new FloatSliderSpec { Min = 0.1f, Max = 5f, Unit = "m" },
        ["SelfPortraitFarClipping"] = new FloatSliderSpec { Min = 0.5f, Max = 50f, Unit = "m" },
        ["SelfPortraitPositionX"] = new FloatSliderSpec { Min = 0f, Max = 100f, Unit = "%" },
        ["SelfPortraitPositionY"] = new FloatSliderSpec { Min = 0f, Max = 100f, Unit = "%" },
        ["SelfPortraitScale"] = new FloatSliderSpec { Min = 5f, Max = 100f, Unit = "%" },
    };

    private static readonly Dictionary<string, (string Val, string Label)[]> ChoiceSpecs =
        new Dictionary<string, (string, string)[]>(StringComparer.Ordinal)
        {
            ["GeneralClockFormat"] = new[] { ("24", "24h"), ("12", "12h") },
            ["GraphicsMsaaLevel"] = new[] { ("0", "Off"), ("2", "2x"), ("4", "4x"), ("8", "8x") },
            ["CameraMsaaLevel"] = new[] { ("0", "Off"), ("2", "2x"), ("4", "4x"), ("8", "8x") },
            ["MirrorMsaaLevel"] = new[] { ("0", "Off"), ("2", "2x"), ("4", "4x"), ("8", "8x") },
            ["GraphicsMaxMirrorResolution"] = new[] { ("512", "512"), ("1024", "1024"), ("2048", "2048"), ("4096", "4096") },
            ["ControlTurnDegree"] = new[] { ("15", "15"), ("30", "30"), ("45", "45"), ("60", "60"), ("90", "90") },
            ["AudioMuteMode"] = new[] { ("0", "Toggle"), ("1", "PTT"), ("2", "PTM") },
            ["IKCalibrationMode"] = new[] { ("0", "T-Pose"), ("1", "Calib 1"), ("2", "Follow") }
        };

    private static readonly (string Val, string Label)[] ContentFilterChoices =
    {
        ("0", "Off"),
        ("1", "Friends"),
        ("2", "All")
    };

    public static List<object> BuildItems()
    {
        if (_cachedItems != null)
            return _cachedItems;

        EnsureOgMetadataLoaded();
        var items = new List<object>();
        var settings = MetaPort.Instance?.settings;
        if (settings == null || SettingsDictField == null)
        {
            return items;
        }

        if (SettingsDictField.GetValue(settings) is not Dictionary<string, CVRSettingsValue> dict)
        {
            return items;
        }

        var ordered = dict
            .OrderBy(k => OgMeta.TryGetValue(k.Key, out var m) ? m.Order : int.MaxValue)
            .ThenBy(k => k.Key, StringComparer.OrdinalIgnoreCase);

        foreach (var kv in ordered)
        {
            string key = kv.Key;
            CVRSettingsValue valObj = kv.Value;
            if (string.IsNullOrEmpty(key) || valObj == null)
                continue;

            if (LegacyAudioVolumeKeys.Contains(key))
                continue;

            OgMeta.TryGetValue(key, out OgSettingMeta og);
            if (HiddenExactKeys.Contains(key) || (og == null && IsHiddenInternalSetting(key)))
            {
                continue;
            }
            string category = (og != null && !string.IsNullOrEmpty(og.Category)) ? og.Category : CategorizeKey(key);
            if (category == "general" && CategorizeKey(key) == "hud")
                category = "hud";
            string sub_tab = !string.IsNullOrEmpty(og?.SubTab)
                ? og.SubTab
                : (category == "safety"
                    ? (key.IndexOf("Prop", StringComparison.OrdinalIgnoreCase) >= 0 ? "props" : "avatars")
                    : string.Empty);
            string group = og != null ? (string.IsNullOrEmpty(og.Group) ? "General" : og.Group) : "Other";
            string label = (og != null && !string.IsNullOrWhiteSpace(og.Label)) ? og.Label : FormatLabel(key);
            string tooltip = og?.Tooltip ?? string.Empty;

            var dto = new SettingItemDto
            {
                key = key,
                label = label,
                tooltip = tooltip,
                category = category,
                sub_tab = sub_tab,
                group = group
            };

            if (valObj is CVRSettingsBool)
            {
                dto.kind = "bool";
                dto.bool_val = settings.GetSettingsBool(key);
                dto.max_val = 1;
                items.Add(dto);
            }
            else if (valObj is CVRSettingsInt)
            {
                int curInt = settings.GetSettingsInt(key);
                dto.int_val = curInt;
                (string Val, string Label)[] choices = og?.Choices;
                if (choices == null && ChoiceSpecs.TryGetValue(key, out var fallbackChoices))
                    choices = fallbackChoices;

                if (choices != null)
                {
                    dto.kind = "int_choice";
                    dto.str_val = curInt.ToString(CultureInfo.InvariantCulture);
                    dto.choice_vals = choices.Select(c => c.Val).ToArray();
                    dto.choice_labels = choices.Select(c => c.Label).ToArray();
                }
                else if (key.StartsWith("ContentFilter", StringComparison.Ordinal)
                    && !key.Contains("Distance") && !key.Contains("Limit") && !key.Contains("MaxDLSize"))
                {
                    dto.kind = "int_choice";
                    dto.str_val = curInt.ToString(CultureInfo.InvariantCulture);
                    dto.max_val = 2;
                    dto.choice_vals = ContentFilterChoices.Select(c => c.Val).ToArray();
                    dto.choice_labels = ContentFilterChoices.Select(c => c.Label).ToArray();
                }
                else if ((og != null && og.HasRange) || IntSliders.ContainsKey(key))
                {
                    dto.kind = "int_slider";
                    dto.min_val = (og != null && og.HasRange) ? og.Min : IntSliders[key].Min;
                    dto.max_val = (og != null && og.HasRange) ? og.Max : IntSliders[key].Max;
                    dto.unit = IntSliders.TryGetValue(key, out var spec) ? spec.Unit : string.Empty;
                }
                else
                {
                    dto.kind = "int_step";
                }
                items.Add(dto);
            }
            else if (valObj is CVRSettingsFloat)
            {
                dto.float_val = settings.GetSettingsFloat(key);
                if ((og != null && og.HasFloatRange) || FloatSliders.ContainsKey(key))
                {
                    dto.kind = "float_slider";
                    if (key == "GraphicsUIOpacity")
                    {
                        dto.float_min = 50f;
                        dto.float_max = 100f;
                    }
                    else
                    {
                        dto.float_min = (og != null && og.HasFloatRange) ? og.FloatMin : FloatSliders[key].Min;
                        dto.float_max = (og != null && og.HasFloatRange) ? og.FloatMax : FloatSliders[key].Max;
                    }
                    dto.unit = FloatSliders.TryGetValue(key, out var fspec) ? fspec.Unit : string.Empty;
                }
                else
                {
                    dto.kind = "float_step";
                }
                items.Add(dto);
            }
            else if (valObj is CVRSettingsString)
            {
                string curStr = settings.GetSettingsString(key) ?? string.Empty;
                dto.str_val = curStr;
                (string Val, string Label)[] choices = GetDynamicChoices(key) ?? og?.Choices;
                if (choices == null && ChoiceSpecs.TryGetValue(key, out var fallbackChoices))
                    choices = fallbackChoices;

                if (choices != null && choices.Length > 0)
                {
                    dto.kind = "str_choice";
                    dto.choice_vals = choices.Select(c => c.Val).ToArray();
                    dto.choice_labels = choices.Select(c => c.Label).ToArray();
                }
                else
                {
                    dto.kind = "string_ro";
                }
                items.Add(dto);
            }
        }

        _cachedItems = items;
        return items;
    }

    private sealed class SettingItemDto
    {
        public string key;
        public string label;
        public string tooltip;
        public string category;
        public string sub_tab;
        public string group;
        public string kind;
        public bool bool_val;
        public int int_val;
        public float float_val;
        public string str_val = string.Empty;
        public int min_val;
        public int max_val;
        public float float_min;
        public float float_max;
        public string unit = string.Empty;
        public string[] choice_vals = Array.Empty<string>();
        public string[] choice_labels = Array.Empty<string>();
    }

    // The game only persists settings when settingsHaveChanged is raised, as its own pages do.
    private static void WriteSetting(string key, string value)
    {
        var settings = MetaPort.Instance?.settings;
        if (settings == null)
            return;
        settings.SetSetting(key, value);
        settings.settingsHaveChanged = true;
        InvalidateCache();
    }

    public static void SetBool(string key, bool value)
    {
        if (!string.IsNullOrWhiteSpace(key))
        {
            WriteSetting(key, value ? "True" : "False");
        }
    }

    public static void SetInt(string key, int value)
    {
        if (!string.IsNullOrWhiteSpace(key))
        {
            WriteSetting(key, value.ToString(CultureInfo.InvariantCulture));
        }
    }

    public static void SetFloat(string key, float value)
    {
        if (!string.IsNullOrWhiteSpace(key) && !float.IsNaN(value) && !float.IsInfinity(value))
        {
            WriteSetting(key, value.ToString("0.###", CultureInfo.InvariantCulture));
        }
    }

    public static void SetString(string key, string value)
    {
        if (!string.IsNullOrWhiteSpace(key))
        {
            WriteSetting(key, value ?? string.Empty);
        }
    }

    private static readonly HashSet<string> HiddenExactKeys = new HashSet<string>(StringComparer.Ordinal)
    {
        "GeneralVideoPlayerTrustedHosts",
        "GeneralUIPrimaryColourMaxLuma",
        "GeneralUIColourizeMenu",
        "GeneralUIGroupModerationNeverShow",
        "GeneralUIChangelogVersion",
        "NameplateRank",
        "MiniMeEnabled",
        "QuickMenuAnchorToHand",
        "AvatarSettingsAutoApply",
        "AvatarHeight",
        "IncludeNSFWInSearch",
        "IncludeNSFWInDiscover",
        "PlayerColorUsePrimaryAsEmission",
        "PenSelectedPalette",
        "PenThickness",
        "PenSmoothness",
        "PenAnalogThickness",
        "ExperimentalConceptMirror"
    };

    private static bool IsHiddenInternalSetting(string key)
    {
        if (HiddenExactKeys.Contains(key))
            return true;

        if (key.EndsWith("LastCustom", StringComparison.Ordinal)
            || key.EndsWith("-Last", StringComparison.Ordinal)
            || key.EndsWith("Last", StringComparison.Ordinal)
            || key.EndsWith("Vr", StringComparison.Ordinal)
            || key.EndsWith("Desktop", StringComparison.Ordinal))
            return true;

        return key.StartsWith("Version", StringComparison.Ordinal)
            || key == "GraphicsFancyTransition"
            || key == "GraphicsMenuFramerateTarget"
            || key == "PortalVersion"
            || key.StartsWith("SelfModeration", StringComparison.Ordinal)
            || key.StartsWith("InstanceCreationInitialSetting", StringComparison.Ordinal)
            || key.StartsWith("HomeInstanceCreationSetting", StringComparison.Ordinal)
            || key.StartsWith("Keyboard", StringComparison.Ordinal)
            || key.StartsWith("PersonalMirror", StringComparison.Ordinal)
            || key.StartsWith("SelfPortrait", StringComparison.Ordinal)
            || key.StartsWith("ComfortAlignment", StringComparison.Ordinal)
            || key.StartsWith("PlayerColorPrimary", StringComparison.Ordinal)
            || key.StartsWith("PlayerColorSecondary", StringComparison.Ordinal)
            || key.StartsWith("PenColorPalette", StringComparison.Ordinal)
            || key.StartsWith("PortableCamera_", StringComparison.Ordinal)
            || key.StartsWith("StereoscopicCapture_", StringComparison.Ordinal)
            || key.StartsWith("CaptureIntegrations_", StringComparison.Ordinal)
            || key.StartsWith("GraphicsTransitionColor", StringComparison.Ordinal)
            || key.StartsWith("Last", StringComparison.Ordinal)
            || key.StartsWith("ContentSort", StringComparison.Ordinal);
    }

    private static string CategorizeKey(string key)
    {
        if (key.StartsWith("Audio", StringComparison.Ordinal)) return "audio";
        if (key.StartsWith("Graphics", StringComparison.Ordinal) || key.EndsWith("MsaaLevel", StringComparison.Ordinal) || key.StartsWith("Portal", StringComparison.Ordinal)) return "graphics";
        if (key.StartsWith("Control", StringComparison.Ordinal) || key.StartsWith("FingerGesture", StringComparison.Ordinal) || key.StartsWith("GravityRotation", StringComparison.Ordinal)) return "controls";
        if (key.StartsWith("IK", StringComparison.Ordinal) || key == "GeneralEnableRunningAnimationFullBody") return "ik";
        if (key.StartsWith("HUD", StringComparison.Ordinal) || key.StartsWith("Hud", StringComparison.Ordinal) || key.StartsWith("Nameplate", StringComparison.Ordinal) || key.StartsWith("MessageSystem", StringComparison.Ordinal)) return "hud";
        if (key.StartsWith("Interaction", StringComparison.Ordinal) || key.StartsWith("Haptic", StringComparison.Ordinal)) return "interactions";
        if (key.StartsWith("Implementation", StringComparison.Ordinal)) return "implementation";
        if (key.StartsWith("ContentFilter", StringComparison.Ordinal) || key.StartsWith("FilterUser", StringComparison.Ordinal) || key.Contains("NSFW")) return "safety";
        if (key.Contains("Cache")) return "cache";
        if (key.StartsWith("Experimental", StringComparison.Ordinal)) return "experimental";
        return "general";
    }

    private static readonly (string Prefix, string Replacement)[] LabelPrefixes =
    {
        ("HUDCustomization", ""), ("HudCustomization", ""), ("NameplateCustomization", ""), ("NameplateLocalCustomization", ""),
        ("MessageSystemQM", ""), ("ContentFilterProps", "Props "), ("ContentFilter", ""),
        ("ImplementationRichPresence", "Rich Presence "), ("ImplementationFaceTracking", "Face Track "), ("Implementation", ""),
        ("InteractionDynamicBoneInterCollision", "DynBone "), ("InteractionDynamicBone", ""),
        ("InteractionHapticsTriggers", "Haptic "), ("InteractionProps", ""), ("Interaction", ""),
        ("ExperimentalAdvancedSafety", "Adv Safety "), ("ExperimentalBundleVerifier", "Verifier "),
        ("ExperimentalGizmos", "Gizmo "), ("Experimental", ""),
        ("AudioPlayerVoiceAttenuation", "Voice "), ("AudioInput", "Mic "), ("Audio", ""),
        ("Graphics", ""), ("General", ""), ("Control", ""), ("TextComms", ""), ("ChatBox", ""),
        ("HapticTouch", ""), ("IKDesktop", "Desktop "), ("IK", "")
    };

    private static string FormatLabel(string key)
    {
        string trimmed = key;
        foreach (var (prefix, replacement) in LabelPrefixes)
        {
            if (trimmed.StartsWith(prefix, StringComparison.Ordinal) && trimmed.Length > prefix.Length)
            {
                trimmed = replacement + trimmed.Substring(prefix.Length);
                break;
            }
        }

        var sb = new StringBuilder(trimmed.Length + 8);
        for (int i = 0; i < trimmed.Length; i++)
        {
            char c = trimmed[i];
            if (i > 0 && char.IsUpper(c) && (char.IsLower(trimmed[i - 1]) || (i + 1 < trimmed.Length && char.IsLower(trimmed[i + 1]))))
            {
                if (sb.Length > 0 && sb[sb.Length - 1] != ' ')
                    sb.Append(' ');
            }
            sb.Append(c);
        }
        return sb.ToString().Trim();
    }
}
