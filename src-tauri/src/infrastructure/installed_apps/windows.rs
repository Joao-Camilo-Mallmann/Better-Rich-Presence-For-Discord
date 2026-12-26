//! Installed apps on Windows: the shell's AppsFolder, which is what the Start
//! menu shows.

use windows::core::{Interface, GUID, PWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2,
    SHGetKnownFolderItem, KF_FLAG_DEFAULT, SIGDN_NORMALDISPLAY,
};

use super::shortcut::started_process;
use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::FoundApp;

/// `System.Link.TargetParsingPath`: the program a shortcut starts.
const TARGET: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
    pid: 2,
};
/// `System.Link.Arguments`.
const ARGUMENTS: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x436f2667_14e2_4feb_b30a_146c53b5b674),
    pid: 100,
};

/// Ends COM on this thread, also after an error.
struct Com;

impl Com {
    fn start() -> windows::core::Result<Self> {
        // SAFETY: paired with `CoUninitialize` in `drop`, on the same thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `start` initialized COM on this thread.
        unsafe { CoUninitialize() };
    }
}

/// Takes over a string the shell allocated.
fn take(text: windows::core::Result<PWSTR>) -> Option<String> {
    let text = text.ok()?;
    // SAFETY: the shell returns a null-terminated string that the caller frees.
    unsafe {
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const _));
        copy
    }
}

pub fn find(catalog: &AppCatalog) -> Result<Vec<FoundApp>, String> {
    read_apps_folder(catalog).map_err(|error| format!("{:?}", error.code()))
}

fn read_apps_folder(catalog: &AppCatalog) -> windows::core::Result<Vec<FoundApp>> {
    let _com = Com::start()?;
    let mut apps = Vec::new();
    // SAFETY: COM is initialized on this thread and outlives every interface.
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            let mut fetched = 0;
            if items.Next(&mut next, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = next[0].take() else { break };
            let Ok(details) = item.cast::<IShellItem2>() else {
                continue;
            };
            // Store apps have no target and are left out.
            let Some(target) = take(details.GetString(&TARGET)) else {
                continue;
            };
            let arguments = take(details.GetString(&ARGUMENTS)).unwrap_or_default();
            if let Some(process_name) = started_process(&target, &arguments, catalog) {
                let name = take(item.GetDisplayName(SIGDN_NORMALDISPLAY));
                apps.push(FoundApp {
                    is_variant: !arguments.trim().is_empty(),
                    ..FoundApp::new(&process_name, Some(&target), name, catalog)
                });
            }
        }
    }
    Ok(apps)
}
