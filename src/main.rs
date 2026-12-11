mod theme; mod canvas; mod text; mod shell; mod apps; mod widgets; mod icons; mod filetype;
use canvas::Canvas;
use shell::{App, AppKind, Shell};
use text::Fonts;

fn save_png(canvas: &Canvas, path: &std::path::Path) {
    let mut img = image::RgbImage::new(canvas.w as u32, canvas.h as u32);
    for y in 0..canvas.h { for x in 0..canvas.w { let p=canvas.pixels[y*canvas.w+x]; img.put_pixel(x as u32,y as u32, image::Rgb([(p>>16) as u8,(p>>8) as u8,p as u8])); } }
    img.save(path).expect("save png");
    println!("wrote {}", path.display());
}

fn screenshot_mode(outdir: &str) {
    let dir = std::path::PathBuf::from(outdir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut fonts = Fonts::load();
    let render = |shell: &mut Shell, fonts: &mut Fonts, name: &str| {
        let mut canvas = Canvas::new(1280,800);
        shell.render_mut(&mut canvas, fonts);
        save_png(&canvas, &dir.join(name));
    };
    // 01 desktop
    { let mut s=Shell::new(); s.clock="09:41:07".into(); render(&mut s,&mut fonts,"01-desktop.png"); }
    // 02 terminal
    { let mut s=Shell::new(); s.clock="09:41:07".into(); let id=s.open_app(AppKind::Terminal);
      if let Some(w)=s.window_mut(id){ w.x=300; w.y=120; w.w=820; w.h=520; if let App::Terminal(t)=&mut w.app { t.run("help"); t.run("ls"); t.run("about"); t.input="echo BRUTALISM IS HONEST".into(); } }
      render(&mut s,&mut fonts,"02-terminal.png"); }
    // 03 editor
    { let mut s=Shell::new(); s.clock="09:41:07".into(); let id=s.open_app(AppKind::Editor);
      if let Some(w)=s.window_mut(id){ w.x=260; w.y=100; w.w=820; w.h=560; if let App::Editor(e)=&mut w.app { e.set_text("MAGMASANTI MANIFESTO\n\n1. FORM IS A RECTANGLE.\n2. COLOUR IS GREY, BLACK, AND ONE YELLOW.\n3. NO SHADOWS. NO GRADIENTS. NO ROUNDED CORNERS.\n4. STRUCTURE MUST BE VISIBLE.\n5. ORNAMENT IS A LIE. A BORDER IS HONEST.\n6. TYPE IS LOUD: OSWALD FOR HEADLINES,\n   COURIER FOR THE TRUTH YOU TYPE YOURSELF.\n\nBUILD IN THE OPEN. SHIP THE CONCRETE."); e.status="MANIFESTO.TXT — UNSAVED".into(); } }
      render(&mut s,&mut fonts,"03-editor.png"); }
    // 04 files — use project dir
    { let mut s=Shell::new(); s.clock="09:41:07".into(); let proj=std::env::current_dir().unwrap(); let id=s.open_files_at(proj); if let Some(w)=s.window_mut(id){ w.x=280; w.y=100; w.w=760; w.h=540; if let App::Files(f)=&mut w.app { f.selected=Some(1); } } render(&mut s,&mut fonts,"04-files.png"); }
    // 05 all apps
    { let mut s=Shell::new(); s.clock="09:41:07".into();
      let e=s.open_app(AppKind::Editor); if let Some(w)=s.window_mut(e){ w.x=60; w.y=70; w.w=620; w.h=440; if let App::Editor(ed)=&mut w.app { ed.set_text("NOTES\n\n- palette locked\n- borders: 2px black\n- yellow: #FFD400 only"); } }
      let f=s.open_app(AppKind::Files); if let Some(w)=s.window_mut(f){ w.x=620; w.y=90; w.w=600; w.h=420; if let App::Files(fi)=&mut w.app { fi.selected=Some(0); } }
      let t=s.open_app(AppKind::Terminal); if let Some(w)=s.window_mut(t){ w.x=340; w.y=300; w.w=820; w.h=400; if let App::Terminal(tm)=&mut w.app { tm.run("about"); tm.run("pwd"); tm.input="ls -l".into(); } }
      s.focus(t);
      render(&mut s,&mut fonts,"05-all-apps.png"); }
    // 06 progress bar — file explorer large, storage progress band in view
    { let mut s=Shell::new(); s.clock="09:41:07".into(); let proj=std::env::current_dir().unwrap(); let id=s.open_files_at(proj); if let Some(w)=s.window_mut(id){ w.x=140; w.y=90; w.w=1000; w.h=600; if let App::Files(f)=&mut w.app { f.selected=Some(1); } } render(&mut s,&mut fonts,"06-progress.png"); }
    println!("screenshots done in {}", dir.display());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos)=args.iter().position(|a| a=="--screenshot") {
        let out = args.get(pos+1).cloned().unwrap_or_else(|| "screenshots".into());
        screenshot_mode(&out); return;
    }
    run_window();
}

fn run_window() {
    use std::num::NonZeroU32;
    use std::rc::Rc;
    use winit::event::{ElementState, Event, KeyEvent, MouseButton, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoop};
    use winit::keyboard::{Key, NamedKey};
    use winit::window::WindowBuilder;
    let event_loop = EventLoop::new().unwrap();
    let window = Rc::new(WindowBuilder::new().with_title("MAGMASANTI").with_inner_size(winit::dpi::LogicalSize::new(1280.0,800.0)).build(&event_loop).unwrap());
    let context = softbuffer::Context::new(window.clone()).unwrap();
    let mut surface = softbuffer::Surface::new(&context, window.clone()).unwrap();
    let mut fonts = Fonts::load();
    let mut shell = Shell::new();
    let mut mouse=(0i32,0i32);
    let mut last_clock = std::time::Instant::now();
    event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::WaitUntil(std::time::Instant::now()+std::time::Duration::from_millis(500)));
        match event {
            Event::WindowEvent{event: WindowEvent::CloseRequested,..}=> elwt.exit(),
            Event::WindowEvent{event: WindowEvent::Resized(size),..}=>{ if let (Some(w),Some(h))=(NonZeroU32::new(size.width),NonZeroU32::new(size.height)){ let _=surface.resize(w,h);} window.request_redraw(); }
            Event::WindowEvent{event: WindowEvent::CursorMoved{position,..},..}=>{ mouse=(position.x as i32, position.y as i32); shell.handle_mouse_move(mouse.0,mouse.1); if shell.drag.is_some(){window.request_redraw();} }
            Event::WindowEvent{event: WindowEvent::MouseInput{state: ElementState::Pressed, button: MouseButton::Left,..},..}=>{ let size=window.inner_size(); shell.handle_click(mouse.0,mouse.1,size.width as i32,size.height as i32); window.request_redraw(); }
            Event::WindowEvent{event: WindowEvent::MouseInput{state: ElementState::Released, button: MouseButton::Left,..},..}=>{ shell.handle_mouse_release(); }
            Event::WindowEvent{event: WindowEvent::KeyboardInput{event: KeyEvent{state: ElementState::Pressed, logical_key, text, ..},..},..}=>{
                handle_key(&mut shell, &logical_key, text.as_deref());
                window.request_redraw();
            }
            Event::WindowEvent{event: WindowEvent::RedrawRequested,..}=>{
                if last_clock.elapsed().as_secs()>=1 { shell.clock=shell::current_clock(); shell.blink=!shell.blink; last_clock=std::time::Instant::now(); }
                let size=window.inner_size(); let (w,h)=(size.width as usize, size.height as usize);
                if w==0||h==0{return;}
                if let (Some(nw),Some(nh))=(NonZeroU32::new(size.width),NonZeroU32::new(size.height)){ let _=surface.resize(nw,nh); }
                let mut canvas=Canvas::new(w,h);
                shell.render_mut(&mut canvas, &mut fonts);
                if let Ok(mut buf)=surface.buffer_mut(){ for (dst,src) in buf.iter_mut().zip(canvas.pixels.iter()){*dst=*src;} let _=buf.present(); }
            }
            Event::AboutToWait=>{ window.request_redraw(); }
            _=>{}
        }
    }).unwrap();
}

fn handle_key(shell: &mut Shell, key: &winit::keyboard::Key, text: Option<&str>) {
    use winit::keyboard::{Key, NamedKey};
    let fid = match shell.focused { Some(id)=>id, None=>return };
    let idx = match shell.windows.iter().position(|w|w.id==fid){Some(i)=>i,None=>return};
    match &mut shell.windows[idx].app {
        App::Editor(e)=>{
            match key {
                Key::Named(NamedKey::Backspace)=>e.backspace(),
                Key::Named(NamedKey::Delete)=>e.delete(),
                Key::Named(NamedKey::Enter)=>e.newline(),
                Key::Named(NamedKey::ArrowLeft)=>e.move_left(),
                Key::Named(NamedKey::ArrowRight)=>e.move_right(),
                Key::Named(NamedKey::ArrowUp)=>e.move_up(),
                Key::Named(NamedKey::ArrowDown)=>e.move_down(),
                Key::Named(NamedKey::Tab)=>{e.insert_char(' ');e.insert_char(' ');e.insert_char(' ');e.insert_char(' ');}
                _=>{ if let Some(t)=text { for ch in t.chars(){ if !ch.is_control(){e.insert_char(ch);} } } }
            }
        }
        App::Terminal(t)=>{
            match key {
                Key::Named(NamedKey::Backspace)=>{t.input.pop();}
                Key::Named(NamedKey::Enter)=>t.submit(),
                _=>{ if let Some(txt)=text { for ch in txt.chars(){ if !ch.is_control(){t.input.push(ch);} } } }
            }
        }
        App::Files(f)=>{
            match key {
                Key::Named(NamedKey::ArrowUp)=>{ let s=f.selected.unwrap_or(0); f.selected=Some(s.saturating_sub(1)); }
                Key::Named(NamedKey::ArrowDown)=>{ let s=f.selected.map(|v|v+1).unwrap_or(0); if s<f.entries.len(){f.selected=Some(s);} }
                Key::Named(NamedKey::Enter)=>{ let _=f.activate_selected(); }
                Key::Named(NamedKey::Backspace)=>f.up(),
                _=>{}
            }
        }
    }
}
