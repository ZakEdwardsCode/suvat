"""Every system call goes to a file the Series S is known to have (seen working in Apogee). kernel32 and combase aren't on that list"""
import re,glob,sys
W={"heap-l1-1-0":"GetProcessHeap HeapAlloc HeapFree","libraryloader-l1-2-0":"LoadLibraryExA FreeLibrary GetProcAddress","errorhandling-l1-1-0":"GetLastError","localization-l1-2-0":"FormatMessageW","com-l1-1-0":"CoCreateFreeThreadedMarshaler CoTaskMemAlloc CoTaskMemFree CoCreateInstance CoInitializeEx CoUninitialize RoGetAgileReference","com-l1-1-1":"CoIncrementMTAUsage","synch-l1-1-0":"CreateEventW SetEvent WaitForSingleObject","handle-l1-1-0":"CloseHandle"}
M={f:f"api-ms-win-core-{k}.dll" for k,v in W.items() for f in v.split()}; M["EncodePointer"]="kernelbase.dll"
for p in glob.glob(sys.argv[1]+"/windows-*/src/**/*.rs",recursive=True):
    s=open(p).read(); n=re.sub(r'link!\("[^"]+" "system" fn (\w+)',lambda m: re.sub(r'"[^"]+"','"%s"'%M[m[1]],m[0],count=1) if m[1] in M else m[0],s)
    if n!=s: open(p,'w').write(n)

# The app marks its own threads, so the retry that would ask for one more system file is left out
import os
p=sys.argv[1]+"/windows-core/src/imp/factory_cache.rs"; s=open(p).read()
if "If combase hasn't been loaded yet" in s:
    i=s.index("        // If combase hasn't been loaded yet"); j=s.index("        code\n    };",i); open(p,"w").write((s[:i]+s[j:]).replace("let mut code = get_com_factory();","let code = get_com_factory();"))
