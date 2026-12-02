using System;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
using Microsoft.Win32;

internal static class Program
{
    private static readonly Guid Clsid = new Guid("D5F5053A-9585-4D80-8F6F-7B6587CEFB93");
    private const int Normal = 100;
    private static object handler;
    private static MethodInfo getConfig, getColor, setColor;
    private static Type devicesType, colorInfoType, commandType;
    private static int minValue, maxValue;
    private static string adapterName;

    private static int Main(string[] args)
    {
        try
        {
            if (!Initialize())
            {
                Console.Error.WriteLine("Intel DataHandler COM component or type library was not found.");
                return 2;
            }

            if (args.Length == 0 || args[0] == "--probe")
            {
                Console.WriteLine(maxValue.ToString() + "|" + AdapterName());
                return 0;
            }

            if (args[0] == "--get")
            {
                object current = ReadSaturation(out handlerDevicesDummy, out targetDummy);
                Console.WriteLine((Normal + ToInt(current, "fCurrent")).ToString());
                return 0;
            }

            if (args[0] == "--set" && args.Length > 1)
            {
                int percent;
                if (!Int32.TryParse(args[1], out percent))
                {
                    Console.Error.WriteLine("Invalid saturation value: " + args[1]);
                    return 1;
                }
                SetVibrance(percent);
                return 0;
            }

            Console.Error.WriteLine("Usage: AetherIntelBridge.exe [--probe|--get|--set <percent>]");
            return 1;
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine(ex.ToString());
            return 3;
        }
    }

    // C# 5-compatible holders used for out parameters in --get.
    private static object handlerDevicesDummy;
    private static uint[] targetDummy;

    private static string AdapterName()
    {
        return String.IsNullOrEmpty(adapterName) ? "Intel Graphics" : adapterName;
    }

    private static bool Initialize()
    {
        if (Type.GetTypeFromCLSID(Clsid, false) == null) return false;
        ITypeLib lib = LoadTypeLibrary();
        if (lib == null) return false;

        Assembly interop = new TypeLibConverter().ConvertTypeLibToAssembly(
            lib, "igfxDHLib.Runtime.dll", TypeLibImporterFlags.None,
            new ImporterSink(), null, null, "igfxDHLib", null);

        Type iface = interop.GetTypes().First(t => t.IsInterface && t.GetMethod("get_color") != null);
        getConfig = iface.GetMethod("get_CurrentConfig");
        getColor = iface.GetMethod("get_color");
        setColor = iface.GetMethod("set_color");
        devicesType = getColor.GetParameters()[1].ParameterType.GetElementType();
        colorInfoType = devicesType.GetField("Device").FieldType.GetElementType();
        commandType = devicesType.GetField("Command").FieldType;
        handler = Activator.CreateInstance(Type.GetTypeFromCLSID(Clsid, true));

        object brand = iface.GetProperty("BrandInfo").GetValue(handler, null);
        adapterName = Convert.ToString(brand.GetType().GetField("wcAdapterName").GetValue(brand)).Trim();

        object saturation = ReadSaturation(out handlerDevicesDummy, out targetDummy);
        minValue = Math.Max(0, Normal + ToInt(saturation, "fMin"));
        maxValue = Normal + ToInt(saturation, "fMax");
        if (maxValue < minValue) maxValue = minValue;
        return true;
    }

    private static void SetVibrance(int percent)
    {
        int clamped = Math.Max(minValue, Math.Min(420, percent));
        int value = clamped - Normal;

        object devices;
        uint[] targets;
        ReadSaturation(out devices, out targets);
        devicesType.GetField("Command").SetValue(devices, Enum.Parse(commandType, "CHANGE_DEVICE_COLOR"));

        Array list = (Array)devicesType.GetField("Device").GetValue(devices);
        for (int i = 0; i < list.Length; i++)
        {
            object info = list.GetValue(i);
            FieldInfo saturationField = colorInfoType.GetField("Saturation");
            object saturation = saturationField.GetValue(info);
            FieldInfo current = saturation.GetType().GetField("fCurrent");
            current.SetValue(saturation, Convert.ChangeType(value, current.FieldType));
            saturationField.SetValue(info, saturation);
            list.SetValue(info, i);
        }
        devicesType.GetField("Device").SetValue(devices, list);

        uint[] validTargets = targets.Where(t => t != 0).ToArray();
        if (validTargets.Length == 0) validTargets = new uint[] { 0u };
        foreach (uint target in validTargets)
        {
            setColor.Invoke(handler, new object[] { target, devices, 0u });
        }
    }

    private static object ReadSaturation(out object devices, out uint[] targets)
    {
        object config = Activator.CreateInstance(getConfig.GetParameters()[0].ParameterType.GetElementType());
        object[] configArgs = new object[] { config };
        getConfig.Invoke(handler, configArgs);
        config = configArgs[0];

        object topology = config.GetType().GetField("systemTopology").GetValue(config);
        Array paths = (Array)topology.GetType().GetField("pathInfo").GetValue(topology);
        int count = Math.Min(3, paths.Length);
        targets = new uint[count];
        uint mask = 0;
        for (int i = 0; i < count; i++)
        {
            object path = paths.GetValue(i);
            targets[i] = Convert.ToUInt32(path.GetType().GetField("dwTargetId").GetValue(path));
            mask |= targets[i];
        }

        devices = Activator.CreateInstance(devicesType);
        devicesType.GetField("ulDevices").SetValue(devices, mask);
        devicesType.GetField("Device").SetValue(devices, Array.CreateInstance(colorInfoType, 3));
        devicesType.GetField("Command").SetValue(devices, Enum.Parse(commandType, "GET_COLOR"));
        object[] colorArgs = new object[] { 0u, devices };
        getColor.Invoke(handler, colorArgs);
        devices = colorArgs[1];

        Array list = (Array)devicesType.GetField("Device").GetValue(devices);
        return colorInfoType.GetField("Saturation").GetValue(list.GetValue(0));
    }

    private static int ToInt(object value, string field)
    {
        return (int)Math.Round(Convert.ToDouble(value.GetType().GetField(field).GetValue(value)));
    }

    private static ITypeLib LoadTypeLibrary()
    {
        string clsidPath = @"CLSID\{" + Clsid.ToString() + @"}";
        RegistryKey clsidKey = Registry.ClassesRoot.OpenSubKey(clsidPath);
        string libId = null;
        if (clsidKey != null)
        {
            using (clsidKey)
            {
                RegistryKey typeLibKey = clsidKey.OpenSubKey("TypeLib");
                if (typeLibKey != null)
                {
                    using (typeLibKey) libId = typeLibKey.GetValue(null) as string;
                }
            }
        }

        Guid libGuid;
        if (!String.IsNullOrEmpty(libId) && Guid.TryParse(libId, out libGuid))
        {
            RegistryKey versions = Registry.ClassesRoot.OpenSubKey(@"TypeLib\" + libId);
            if (versions != null)
            {
                using (versions)
                {
                    string[] versionNames = versions.GetSubKeyNames();
                    Array.Sort(versionNames);
                    Array.Reverse(versionNames);
                    foreach (string version in versionNames)
                    {
                        string[] parts = version.Split('.');
                        short major, minor;
                        if (parts.Length == 2 &&
                            Int16.TryParse(parts[0], System.Globalization.NumberStyles.HexNumber, null, out major) &&
                            Int16.TryParse(parts[1], System.Globalization.NumberStyles.HexNumber, null, out minor))
                        {
                            ITypeLib registered;
                            if (LoadRegTypeLib(ref libGuid, major, minor, 0, out registered) == 0)
                                return registered;
                        }
                    }
                }
            }
        }

        RegistryKey serverKey = Registry.ClassesRoot.OpenSubKey(clsidPath + @"\InprocServer32");
        string server = null;
        if (serverKey != null)
        {
            using (serverKey) server = serverKey.GetValue(null) as string;
        }
        if (!String.IsNullOrEmpty(server))
        {
            ITypeLib embedded;
            if (LoadTypeLibEx(Environment.ExpandEnvironmentVariables(server), 2, out embedded) == 0)
                return embedded;
        }
        return null;
    }

    [DllImport("oleaut32.dll")]
    private static extern int LoadRegTypeLib(ref Guid libId, short major, short minor, int lcid, out ITypeLib typeLib);

    [DllImport("oleaut32.dll", CharSet = CharSet.Unicode)]
    private static extern int LoadTypeLibEx(string file, int regKind, out ITypeLib typeLib);

    private sealed class ImporterSink : ITypeLibImporterNotifySink
    {
        public void ReportEvent(ImporterEventKind eventKind, int eventCode, string eventMsg) { }
        public Assembly ResolveRef(object typeLib) { return null; }
    }
}
