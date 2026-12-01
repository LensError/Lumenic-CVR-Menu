using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using LumenicMenu.Native;
using MelonLoader;
using MelonLoader.Utils;
using Newtonsoft.Json.Linq;

namespace LumenicMenu.Bridge;

internal sealed class LocaleInfoDto
{
    public string code;
    public string native_name;
    public string english_name;
    public bool native_validated;
    public bool is_custom;
}

internal static class LocaleLoader
{
    private const string EmbeddedLocalePrefix = "LumenicMenu.native_ui.locales.";

    public static string LocalesDirectory => Path.Combine(MelonEnvironment.UserDataDirectory, "LumenicMenu", "locales");

    public static List<LocaleInfoDto> DiscoverAvailableLocales()
    {
        var result = new List<LocaleInfoDto>();
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        // Discover built-in locales directly from embedded JSON resources (only "en" is assumed as default fallback).
        Assembly asm = Assembly.GetExecutingAssembly();
        foreach (string resName in asm.GetManifestResourceNames())
        {
            if (!resName.EndsWith(".json", StringComparison.OrdinalIgnoreCase))
                continue;
            if (resName.IndexOf(".locales.", StringComparison.OrdinalIgnoreCase) < 0
                && !resName.StartsWith(EmbeddedLocalePrefix, StringComparison.OrdinalIgnoreCase))
                continue;

            try
            {
                using Stream stream = asm.GetManifestResourceStream(resName);
                if (stream == null)
                    continue;
                using var reader = new StreamReader(stream);
                string raw = reader.ReadToEnd();
                string fallbackCode = Path.GetFileNameWithoutExtension(resName);
                int lastDot = fallbackCode.LastIndexOf('.');
                if (lastDot >= 0 && lastDot + 1 < fallbackCode.Length)
                    fallbackCode = fallbackCode.Substring(lastDot + 1);

                LocaleInfoDto dto = ParseLocaleMetadata(raw, fallbackCode, isCustom: false);
                if (dto != null && seen.Add(dto.code))
                    result.Add(dto);
            }
            catch (Exception ex)
            {
                MelonLogger.Warning($"[LumenicMenu] Failed reading embedded locale '{resName}': {ex.Message}");
            }
        }

        if (!seen.Contains("en"))
        {
            result.Insert(0, new LocaleInfoDto
            {
                code = "en",
                native_name = "English",
                english_name = "English",
                native_validated = true,
                is_custom = false
            });
            seen.Add("en");
        }

        result.Sort((a, b) =>
        {
            bool aEn = string.Equals(a.code, "en", StringComparison.OrdinalIgnoreCase);
            bool bEn = string.Equals(b.code, "en", StringComparison.OrdinalIgnoreCase);
            if (aEn != bEn) return aEn ? -1 : 1;
            return string.Compare(a.code, b.code, StringComparison.OrdinalIgnoreCase);
        });

        try
        {
            string dir = LocalesDirectory;
            if (!Directory.Exists(dir))
                return result;

            foreach (string file in Directory.GetFiles(dir, "*.json"))
            {
                string code = Path.GetFileNameWithoutExtension(file);
                if (!IsSafeLocaleCode(code) || seen.Contains(code))
                    continue;

                try
                {
                    string raw = File.ReadAllText(file);
                    LocaleInfoDto dto = ParseLocaleMetadata(raw, code, isCustom: true);
                    if (dto != null && seen.Add(dto.code))
                        result.Add(dto);
                }
                catch (Exception ex)
                {
                    MelonLogger.Warning($"[LumenicMenu] Failed to parse custom locale metadata '{file}': {ex.Message}");
                }
            }
        }
        catch (Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] Failed scanning custom locales directory: {ex.Message}");
        }

        return result;
    }

    private static LocaleInfoDto ParseLocaleMetadata(string raw, string fallbackCode, bool isCustom)
    {
        if (string.IsNullOrWhiteSpace(raw))
            return null;

        JObject root = JObject.Parse(raw);
        JObject meta = root["_meta"] as JObject;
        string code = meta?.Value<string>("code");
        if (string.IsNullOrWhiteSpace(code) || !IsSafeLocaleCode(code))
            code = fallbackCode;

        string nativeName = meta?.Value<string>("native_name");
        string englishName = meta?.Value<string>("english_name");
        bool nativeValidated = meta?.Value<bool?>("native_validated") ?? false;

        return new LocaleInfoDto
        {
            code = code.Trim(),
            native_name = string.IsNullOrWhiteSpace(nativeName) ? code.Trim() : nativeName.Trim(),
            english_name = string.IsNullOrWhiteSpace(englishName) ? code.Trim() : englishName.Trim(),
            native_validated = nativeValidated,
            is_custom = isCustom
        };
    }

    public static string TryReadOverrideJson(string code)
    {
        if (!IsSafeLocaleCode(code))
            return null;

        try
        {
            string path = Path.Combine(LocalesDirectory, $"{code}.json");
            if (!File.Exists(path))
                return null;
            return File.ReadAllText(path);
        }
        catch (Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] Failed reading locale override '{code}': {ex.Message}");
            return null;
        }
    }

    public static void ApplyActiveLocaleOverride(NativeBridge bridge, string code)
    {
        if (bridge == null || !bridge.IsHealthy)
            return;

        string normalized = string.IsNullOrWhiteSpace(code) ? "en" : code.Trim();
        string overrideJson = TryReadOverrideJson(normalized);
        if (!bridge.SetLocaleOverride(normalized, overrideJson))
        {
            MelonLogger.Warning($"[LumenicMenu] SetLocaleOverride('{normalized}') failed: {bridge.GetLastError()}");
        }
    }

    private static bool IsSafeLocaleCode(string code)
    {
        if (string.IsNullOrWhiteSpace(code) || code.Length > 32)
            return false;

        foreach (char c in code)
        {
            bool ok = (c >= 'a' && c <= 'z')
                || (c >= 'A' && c <= 'Z')
                || (c >= '0' && c <= '9')
                || c == '-'
                || c == '_';
            if (!ok)
                return false;
        }
        return true;
    }
}
