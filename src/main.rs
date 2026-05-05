use std::ffi::c_void;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Memory::*;
use windows::Win32::Foundation::HANDLE;
use eframe::egui;


struct MyTrainer {
    handle: HANDLE,
    base: usize,
    inf_ammo: bool,
}

impl Default for MyTrainer{
    fn default() -> Self {
        Self{
            handle: HANDLE(std::ptr::null_mut()),
            base: 0,
            inf_ammo: false,
        }
    }
}

impl eframe::App for MyTrainer {
    fn ui(&mut self, ctx: &mut egui::Ui, _frame: &mut eframe::Frame){
        egui::CentralPanel::default().show_inside(ctx, |ui| {
            ui.heading("hitman 3 rust trainer");

            if ui.checkbox(&mut self.inf_ammo, "infinite ammo").clicked() {
                toggle_infinite_ammo(self.handle, self.base, self.inf_ammo);
            }

        });
    }
}

#[allow(dead_code)]
fn list_processes(){
    unsafe{
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).expect("failed to get snapshot");

        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop{
                let name = String::from_utf16_lossy(
                    &entry.szExeFile.iter().take_while(|&&c| c != 0).map(|&c| c).collect::<Vec<_>>()
                );

                println!("PID: {} NAME: {}", entry.th32ProcessID, name);

                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
    }
}

fn find_process_with_pid(target: &str) -> Option<u32> {
    unsafe{
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;

        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let name = String::from_utf16_lossy(
                    &entry.szExeFile.iter().take_while(|&&c| c != 0).map(|&c| c).collect::<Vec<_>>()
                );

                if name.to_lowercase().contains(&target.to_lowercase()){
                    return Some(entry.th32ProcessID);
                }

                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        None
    }
}

fn open_process(pid: u32) -> HANDLE {
    unsafe{
        OpenProcess(
            PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION | PROCESS_QUERY_INFORMATION,
            false,
            pid
        ).expect("failed to open process")
    }
}


fn read<T: Copy>(handle: HANDLE, address: usize) -> Option<T> {
    unsafe{
        let mut buffer: T = std::mem::zeroed();
        let mut bytes_read: usize = 0;

        let result = ReadProcessMemory(
            handle,
            address as *const _,
            &mut buffer as *mut T as *mut _,
            std::mem::size_of::<T>(),
            Some(&mut bytes_read),
        );

        (result.is_ok() && bytes_read == std::mem::size_of::<T>()).then_some(buffer)
    }
}

#[allow(dead_code)]
fn write_i32(handle: HANDLE, address: usize, value: i32){
    let mut bytes_written: usize = 0;
    unsafe{
        WriteProcessMemory(
            handle,
            address as * const c_void,
            &value as *const _ as *const c_void,
            std::mem::size_of::<i32>(),
            Some(&mut bytes_written)
        ).expect("failed to write memory");
    }
}

fn write_bytes(handle: HANDLE, address: usize, bytes: &[u8]) {
    unsafe{
        let mut old_protect = PAGE_PROTECTION_FLAGS::default();

        VirtualProtectEx(
            handle, 
            address as *const c_void,
            bytes.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old_protect,
        ).expect("failed to change memory protection");

        WriteProcessMemory(
            handle,
            address as *const _,
            bytes.as_ptr() as *const _,
            bytes.len(),
            None,
        ).expect("failed to write memory");

        let mut _temp = PAGE_PROTECTION_FLAGS::default();
        VirtualProtectEx(
            handle,
            address as *const c_void,
            bytes.len(),
            old_protect,
            &mut _temp,
        ).expect("failed to restore memory protection");
    }
}

fn get_base_address(pid: u32) -> usize {
    unsafe{
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid).expect("snapshot failed");
        let mut entry = MODULEENTRY32W::default();
        entry.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;

        if Module32FirstW(snapshot, &mut entry).is_ok(){
            let base = entry.modBaseAddr as usize;
            println!("BASE: 0x{:x}", base);
            return base;
        }
    }

    0
}

#[allow(dead_code)]
fn get_pointer_address(handle: HANDLE, base: usize, offsets: &[usize]) -> Option<usize> {
    let mut addr = base;
    for &offset in offsets {
        let value = read::<usize>(handle, addr)?;
        addr = value + offset;
    }
    Some(addr)
}

fn toggle_infinite_ammo(handle: HANDLE, base: usize, enable: bool){
    let address = base + 0x48CABC;

    if enable{
        let nops: [u8; 4] = [0x90, 0x90, 0x90, 0x90]; //何もしない
        write_bytes(handle, address, &nops);
        println!("Infinite Ammo: ON");
    } else {
        let original: [u8; 4] = [0x46, 0x89, 0x3C, 0xA1]; //球を減らす命令
        write_bytes(handle, address, &original);
        println!("Infinite Ammo: OFF");
    }
}

fn main() -> eframe::Result<()> {
//    let pid = std::process::id();
    let pid = match find_process_with_pid("hitman") {
        Some(pid) => pid,
        None => {
            println!("process not found");
            return Ok(());
        }
    };

    let handle = open_process(pid);
    let base = get_base_address(pid);


    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "hitman 3 trainer",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(MyTrainer {
                handle,
                base,
                inf_ammo: false,
            }))
        }),
    )       //戻り値だから;いらない
}