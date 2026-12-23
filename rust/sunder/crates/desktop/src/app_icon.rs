//! The window's taskbar and Alt+Tab icon, taken from the icon built into the executable (`icon_resource.rs` links
//! `assets/icon.ico` in as icon 1) at the exact sizes Windows asks for.
//!
//! eframe sets the window icons itself once the window is first active, from the PNG given to the viewport, resampled
//! (Lanczos) to `SM_CXICON` and `SM_CXSMICON`. That blurs the hand-fitted 16 to 40 px frames of `icon.ico`, so this
//! replaces every icon handed to the window with the frame of the right size: icon 1 at `SM_CXICON` / `SM_CXSMICON`
//! for the window's DPI (16 and 32 px at 100 %, 20 and 40 at 125 %, 24 and 48 at 150 %), reloaded when the DPI changes.
//! Without the icon resource (a test build) nothing changes and eframe's icon stays.
//!
//! Shared with the installer, which includes this file with `#[path]`.

/// Use the executable's own icon frames for this process's one top-level window. Installs once.
#[cfg(windows)]
pub fn use_embedded(handle:&impl raw_window_handle::HasWindowHandle){
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::UI::{HiDpi::GetDpiForWindow,WindowsAndMessaging::{GetWindowLongPtrW,SetWindowLongPtrW,GWLP_WNDPROC}};
    let Ok(window)=handle.window_handle() else{return};
    let raw_window_handle::RawWindowHandle::Win32(win32)=window.as_raw() else{return};
    let hwnd=win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;
    if PREVIOUS.load(Ordering::Relaxed)!=0{return;}
    // SAFETY: hwnd is this process's live top-level window, on its own thread.
    if !unsafe{refresh(hwnd,GetDpiForWindow(hwnd))}{return;}
    // SAFETY: as above. The previous procedure is stored before the new one can run: SetWindowLongPtrW returns it, and
    // no message is dispatched in between. (Chains with any wrapper installed earlier, such as platform::watch_moves.)
    unsafe{
        let old=GetWindowLongPtrW(hwnd,GWLP_WNDPROC);
        if old==0{return;}
        PREVIOUS.store(old,Ordering::Relaxed);
        let ours:unsafe extern "system" fn(_,_,_,_)->_=procedure;
        SetWindowLongPtrW(hwnd,GWLP_WNDPROC,ours as usize as isize);
    }
}
#[cfg(not(windows))]
pub fn use_embedded(_handle:&impl raw_window_handle::HasWindowHandle){}

#[cfg(windows)]
static PREVIOUS:std::sync::atomic::AtomicIsize=std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static BIG:std::sync::atomic::AtomicIsize=std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static SMALL:std::sync::atomic::AtomicIsize=std::sync::atomic::AtomicIsize::new(0);

/// Icon 1 of this executable at `size` px; Windows picks the frame of that size (or scales the nearest one). 0 if the
/// executable has no icon resource.
#[cfg(windows)]
unsafe fn load(hwnd:windows_sys::Win32::Foundation::HWND,size:i32)->isize{
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW,LoadImageW,GWLP_HINSTANCE,IMAGE_ICON,LR_DEFAULTCOLOR};
    // The window's instance is the executable's module (winit registers the window class with it).
    let module=unsafe{GetWindowLongPtrW(hwnd,GWLP_HINSTANCE)} as windows_sys::Win32::Foundation::HINSTANCE;
    // MAKEINTRESOURCEW(1): icon group 1, as written by icon_resource.rs.
    (unsafe{LoadImageW(module,1usize as windows_sys::core::PCWSTR,IMAGE_ICON,size,size,LR_DEFAULTCOLOR)}) as isize
}

/// Loads both icons for `dpi` and gives them to the window; false (nothing changed) without an icon resource.
#[cfg(windows)]
unsafe fn refresh(hwnd:windows_sys::Win32::Foundation::HWND,dpi:u32)->bool{
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::UI::{HiDpi::GetSystemMetricsForDpi,WindowsAndMessaging::{DestroyIcon,SendMessageW,ICON_BIG,ICON_SMALL,SM_CXICON,SM_CXSMICON,WM_SETICON}};
    let dpi=if dpi==0{96}else{dpi};
    let (big,small)=unsafe{(load(hwnd,GetSystemMetricsForDpi(SM_CXICON,dpi)),load(hwnd,GetSystemMetricsForDpi(SM_CXSMICON,dpi)))};
    if big==0||small==0{
        // SAFETY: each handle was just loaded by LoadImageW (not LR_SHARED) and is used nowhere else.
        for icon in [big,small]{if icon!=0{unsafe{DestroyIcon(icon as _)};}}
        return false;
    }
    let (old_big,old_small)=(BIG.swap(big,Ordering::Relaxed),SMALL.swap(small,Ordering::Relaxed));
    // SAFETY: hwnd is live; the window keeps the handles, which stay valid until replaced here.
    unsafe{
        SendMessageW(hwnd,WM_SETICON,ICON_BIG as usize,big);
        SendMessageW(hwnd,WM_SETICON,ICON_SMALL as usize,small);
        // The window now holds the new icons, so the ones they replaced (ours, from an earlier DPI) can go.
        for icon in [old_big,old_small]{if icon!=0{DestroyIcon(icon as _);}}
    }
    true
}

#[cfg(windows)]
unsafe extern "system" fn procedure(hwnd:windows_sys::Win32::Foundation::HWND,message:u32,wparam:usize,lparam:isize)->isize{
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CallWindowProcW,ICON_BIG,ICON_SMALL,WM_DPICHANGED,WM_SETICON,WNDPROC};
    // SAFETY: PREVIOUS holds the procedure this one replaced (set before this one was installed).
    let previous:WNDPROC=unsafe{std::mem::transmute::<isize,WNDPROC>(PREVIOUS.load(Ordering::Relaxed))};
    match message{
        // eframe (and winit) hand the window resampled copies of the PNG: pass ours on instead.
        WM_SETICON=>{
            let ours=match wparam as u32{ICON_BIG=>BIG.load(Ordering::Relaxed),ICON_SMALL=>SMALL.load(Ordering::Relaxed),_=>0};
            unsafe{CallWindowProcW(previous,hwnd,message,wparam,if ours!=0{ours}else{lparam})}
        }
        WM_DPICHANGED=>{
            let result=unsafe{CallWindowProcW(previous,hwnd,message,wparam,lparam)};
            // The new DPI is in the low word of wparam (x and y are always equal for top-level windows).
            unsafe{refresh(hwnd,(wparam&0xffff) as u32)};
            result
        }
        _=>unsafe{CallWindowProcW(previous,hwnd,message,wparam,lparam)},
    }
}

#[cfg(test)]
mod tests{
    /// Frames of an .ico file as (width, height, bits per pixel), read from its directory.
    fn frames(ico:&[u8])->Vec<(u32,u32,u16)>{
        let word=|at:usize|u16::from_le_bytes([ico[at],ico[at+1]]);
        assert_eq!((word(0),word(2)),(0,1),"not an icon file");
        (0..word(4) as usize).map(|i|{
            let e=6+16*i;
            let side=|b:u8|if b==0{256}else{u32::from(b)};
            (side(ico[e]),side(ico[e+1]),word(e+6))
        }).collect()
    }

    #[test]fn the_app_icon_has_every_size_windows_asks_for(){
        let ico=include_bytes!("../assets/icon.ico");
        let mut sizes:Vec<u32>=frames(ico).iter().map(|&(w,h,bpp)|{assert_eq!((w,bpp),(h,32),"square 32-bit frames");w}).collect();
        sizes.sort_unstable();
        // 16/32 (100 %), 20/40 (125 %), 24/48 (150 %), 64 and 256 for Explorer's larger views.
        assert_eq!(sizes,[16,20,24,32,40,48,64,256]);
        let png=include_bytes!("../assets/icon.png");
        assert_eq!(&png[1..4],b"PNG");
        let (w,h)=(u32::from_be_bytes(png[16..20].try_into().unwrap()),u32::from_be_bytes(png[20..24].try_into().unwrap()));
        assert_eq!((w,h),(256,256),"icon.png is the 256 px frame given to eframe");
    }
}
