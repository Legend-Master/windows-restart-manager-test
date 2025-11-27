use windows::{
    Win32::System::RestartManager::{
        CCH_RM_SESSION_KEY, RmEndSession, RmForceShutdown, RmRegisterResources, RmShutdown,
        RmStartSession,
    },
    core::{HSTRING, PCWSTR, PWSTR},
};

fn main() {
    // Change this to the file you want to free
    let file_path = HSTRING::from(r"");

    let mut session: u32 = 0;
    let mut session_key_buffer = [0_u16; (CCH_RM_SESSION_KEY as usize) + 1];
    let session_key = PWSTR(session_key_buffer.as_mut_ptr());
    unsafe { RmStartSession(&mut session, None, session_key) }
        .to_hresult()
        .unwrap();
    unsafe { RmRegisterResources(session, Some(&[PCWSTR(file_path.as_ptr())]), None, None) }
        .to_hresult()
        .unwrap();
    unsafe { RmShutdown(session, RmForceShutdown.0 as u32, None) }
        .to_hresult()
        .unwrap();
    unsafe { RmEndSession(session) }.to_hresult().unwrap();
}
