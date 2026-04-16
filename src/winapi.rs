// TO-DO/ROADMAP
// UPDATE EXISTING RUNNING BINARY FOR FUN

// 
// [dependencies.windows]
// version = "0.62.2"
// features = [
//     "Win32_System_SystemInformation",
//     "Win32_System_SystemServices",
//     "Win32_System_Diagnostics_Debug",
//     "Win32_System_WindowsProgramming",
//     "Win32_System_Memory",
//     "Win32_System_ProcessStatus",
//     "Win32_System_Diagnostics",
//     "Win32_Security",
//     "Win32_System_Threading",
//     "Win32_System_Services",
//     "Win32_UI_WindowsAndMessaging",
//     "Win32_System_Diagnostics_ToolHelp",
//     "Win32_System_Kernel",
//     "Win32_UI_Shell",
//     "Win32_Storage_FileSystem",
//     "Win32_System_IO",
//     "Win32_System_Registry"
// ]


// use anyhow::{Result, bail};
// use widestring::U16CString;
// use windows::{Win32::{Foundation::{CloseHandle, HANDLE}, System::{Diagnostics::{Debug::WriteProcessMemory, ToolHelp::*}, Memory::*, Threading::*}}, core::PWSTR};

// pub fn get_pid_by_name(name: &str) -> Result<Option<u32>> {
//     unsafe {
//         let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;

//         let mut entry = PROCESSENTRY32W::default();
//         entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

//         let target = name.to_lowercase();

//         if Process32FirstW(snapshot, &mut entry).is_ok() {
//             loop {
//                 let exe = String::from_utf16_lossy(
//                     &entry.szExeFile[..]
//                         .iter()
//                         .take_while(|&&c| c != 0)
//                         .copied()
//                         .collect::<Vec<u16>>(),
//                 )
//                 .to_lowercase();

//                 if exe == target {
//                     let _ = CloseHandle(snapshot);
//                     return Ok(Some(entry.th32ProcessID));
//                 }

//                 if Process32NextW(snapshot, &mut entry).is_err() {
//                     break;
//                 }
//             }
//         }

//         let _ = CloseHandle(snapshot);
//         Ok(None)
//     }
// }

// pub fn create_process(command: &[String]) -> Result<(u32, HANDLE, HANDLE)> {
//     let cmd = command.join(" ");
//     let wide = U16CString::from_str(&cmd)?;

//     let si = STARTUPINFOW::default();
//     let mut pi = PROCESS_INFORMATION::default();

//     unsafe {
//         CreateProcessW(
//             None,
//                 Some(PWSTR(wide.as_ptr() as *mut u16)),
//             None,
//             None,
//             false,
//             CREATE_SUSPENDED,
//             None,
//             None,
//             &si,
//             &mut pi,
//         )?;

//         Ok((
//             pi.dwProcessId,
//             pi.hThread,
//             pi.hProcess,
//         ))
//     }
// }

// pub fn suspend_process(pid: u32) -> anyhow::Result<Vec<HANDLE>> {
//     unsafe {
//         let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)?;
//         let mut entry = THREADENTRY32 {
//             dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
//             ..Default::default()
//         };

//         let mut handles = Vec::new();

//         if Thread32First(snapshot, &mut entry).is_ok() {
//             loop {
//                 if entry.th32OwnerProcessID == pid {
//                     let h = OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID)?;
//                     SuspendThread(h);
//                     handles.push(h);
//                 }

//                 if Thread32Next(snapshot, &mut entry).is_err() {
//                     break;
//                 }
//             }
//         }

//         Ok(handles)
//     }
// }

// pub fn resume_threads(handles: Vec<HANDLE>) {
//     unsafe {
//         for h in handles {
//             ResumeThread(h);
//             CloseHandle(h);
//         }
//     }
// }

// pub fn get_module_base(pid: u32, module_name: &str) -> anyhow::Result<u64> {
//     unsafe {
//         let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)?;

//         let mut entry = MODULEENTRY32W {
//             dwSize: std::mem::size_of::<MODULEENTRY32W>() as u32,
//             ..Default::default()
//         };

//         if Module32FirstW(snapshot, &mut entry).is_ok() {
//             loop {
//                 let name = String::from_utf16_lossy(&entry.szModule);
//                 if name.contains(module_name) {
//                     return Ok(entry.modBaseAddr as u64);
//                 }

//                 if Module32NextW(snapshot, &mut entry).is_err() {
//                     break;
//                 }
//             }
//         }
//     }

//     Err(anyhow::anyhow!("module not found"))
// }

// pub fn scan_region(handle: HANDLE, base: u64) -> Vec<MEMORY_BASIC_INFORMATION> {
//     let mut addr = base as usize;
//     let mut regions = Vec::new();

//     unsafe {
//         loop {
//             let mut mbi: MEMORY_BASIC_INFORMATION = std::mem::zeroed();

//             if VirtualQueryEx(
//                 handle,
//                 Some(addr as *const _),
//                 &mut mbi,
//                 std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
//             ) == 0 {
//                 break;
//             }

//             regions.push(mbi);

//             addr += mbi.RegionSize;
//         }
//     }

//     regions
// }

// pub fn write_patch(
//     handle: HANDLE,
//     address: u64,
//     data: &[u8],
// ) -> anyhow::Result<()> {
//     unsafe {
//         WriteProcessMemory(
//             handle,
//             address as _,
//             data.as_ptr() as _,
//             data.len(),
//             None,
//         )?;
//     }

//     Ok(())
// }