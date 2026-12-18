//! El vídeo: un MP4 (H.264) con el codificador que ya trae Windows.
use lector::fuente::Imagen;
use std::path::{Path, PathBuf};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{Error, HRESULT, HSTRING};

const SIN_CODIFICADOR: &str = "este Windows no tiene el codificador de vídeo (H.264). Prueba con un GIF";

pub struct Video {
    escribe: IMFSinkWriter,
    pista: u32,
    ancho: u32,
    alto: u32,
    fps: u32,
    van: u32,
    /// Se escribe aparte y solo al acabar ocupa el sitio del bueno.
    a_medias: PathBuf,
    archivo: PathBuf,
    _mf: Encendido,
}
/// Las funciones sueltas de vídeo, buscadas al usarlas: los Windows «N» no las traen, y con un enlace normal la app ni se abriría.
mod suelto {
    use super::*;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::core::{HRESULT, Interface, PCSTR, PCWSTR, s, w};
    type R<T> = windows::core::Result<T>;
    fn de(dll: PCWSTR, nombre: PCSTR) -> R<unsafe extern "system" fn() -> isize> {
        unsafe { GetProcAddress(LoadLibraryW(dll)?, nombre).ok_or_else(|| MF_E_TOPO_CODEC_NOT_FOUND.into()) }
    }
    /// Llama a una función que deja un objeto en su último parámetro.
    fn crea<T: Interface>(f: impl FnOnce(*mut *mut core::ffi::c_void) -> HRESULT) -> R<T> {
        let mut p = std::ptr::null_mut();
        f(&mut p).ok()?;
        if p.is_null() { Err(MF_E_TOPO_CODEC_NOT_FOUND.into()) } else { Ok(unsafe { T::from_raw(p) }) }
    }
    type Sale = *mut *mut core::ffi::c_void;
    pub fn enciende() -> R<()> {
        let f: unsafe extern "system" fn(u32, u32) -> HRESULT = unsafe { std::mem::transmute(de(w!("mfplat.dll"), s!("MFStartup"))?) };
        unsafe { f(MF_VERSION, MFSTARTUP_LITE) }.ok()
    }
    pub fn apaga() {
        if let Ok(f) = de(w!("mfplat.dll"), s!("MFShutdown")) {
            let f: unsafe extern "system" fn() -> HRESULT = unsafe { std::mem::transmute(f) };
            let _ = unsafe { f() };
        }
    }
    pub fn tipo() -> R<IMFMediaType> {
        let f: unsafe extern "system" fn(Sale) -> HRESULT = unsafe { std::mem::transmute(de(w!("mfplat.dll"), s!("MFCreateMediaType"))?) };
        crea(|p| unsafe { f(p) })
    }
    pub fn muestra() -> R<IMFSample> {
        let f: unsafe extern "system" fn(Sale) -> HRESULT = unsafe { std::mem::transmute(de(w!("mfplat.dll"), s!("MFCreateSample"))?) };
        crea(|p| unsafe { f(p) })
    }
    pub fn memoria(n: u32) -> R<IMFMediaBuffer> {
        let f: unsafe extern "system" fn(u32, Sale) -> HRESULT = unsafe { std::mem::transmute(de(w!("mfplat.dll"), s!("MFCreateMemoryBuffer"))?) };
        crea(|p| unsafe { f(n, p) })
    }
    pub fn escritor(p: &Path) -> R<IMFSinkWriter> {
        type F = unsafe extern "system" fn(PCWSTR, Sale, Sale, Sale) -> HRESULT;
        let f: F = unsafe { std::mem::transmute(de(w!("mfreadwrite.dll"), s!("MFCreateSinkWriterFromURL"))?) };
        let n = HSTRING::from(p);
        crea(|o| unsafe { f(PCWSTR(n.as_ptr()), std::ptr::null_mut(), std::ptr::null_mut(), o) })
    }
}
/// Enciende lo de Windows y lo apaga al acabar.
struct Encendido;
impl Encendido {
    fn nuevo() -> Result<Encendido, String> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            if let Err(e) = suelto::enciende() {
                CoUninitialize();
                return Err(dice(e));
            }
        }
        Ok(Encendido)
    }
}
impl Drop for Encendido {
    fn drop(&mut self) {
        unsafe {
            suelto::apaga();
            CoUninitialize();
        }
    }
}
fn dice(e: Error) -> String {
    if [MF_E_TOPO_CODEC_NOT_FOUND, MF_E_INVALIDMEDIATYPE, MF_E_PLATFORM_NOT_INITIALIZED, HRESULT::from_win32(126)].contains(&e.code()) {
        SIN_CODIFICADOR.into()
    } else {
        format!("Windows no ha podido hacer el vídeo: {}", e.message())
    }
}
fn par(a: u32, b: u32) -> u64 {
    (a as u64) << 32 | b as u64
}

impl Video {
    /// El ancho y el alto, pares.
    pub fn nuevo(archivo: &Path, ancho: u32, alto: u32, fps: u32) -> Result<Video, String> {
        let _mf = Encendido::nuevo()?;
        if let Some(d) = archivo.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let a_medias = archivo.with_file_name(format!("{}.{}.a medias.mp4", archivo.file_stem().unwrap_or_default().to_string_lossy(), std::process::id()));
        let tipo = |sub| -> windows::core::Result<IMFMediaType> {
            unsafe {
                let t = suelto::tipo()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, sub)?;
                t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                t.SetUINT64(&MF_MT_FRAME_SIZE, par(ancho, alto))?;
                t.SetUINT64(&MF_MT_FRAME_RATE, par(fps, 1))?;
                t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par(1, 1))?;
                // (los colores, dichos: si no, cada reproductor los supone a su manera)
                t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
                t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
                t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
                t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
                Ok(t)
            }
        };
        let abre = || -> windows::core::Result<(IMFSinkWriter, u32)> {
            unsafe {
                let w = suelto::escritor(&a_medias)?;
                let sale = tipo(&MFVideoFormat_H264)?;
                sale.SetUINT32(&MF_MT_AVG_BITRATE, 14_000_000)?;
                sale.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
                let p = w.AddStream(&sale)?;
                w.SetInputMediaType(p, &tipo(&MFVideoFormat_NV12)?, None)?;
                w.BeginWriting()?;
                Ok((w, p))
            }
        };
        let (escribe, pista) = abre().map_err(|e| {
            let _ = std::fs::remove_file(&a_medias);
            dice(e)
        })?;
        Ok(Video { escribe, pista, ancho, alto, fps, van: 0, a_medias, archivo: archivo.into(), _mf })
    }
    pub fn suma(&mut self, i: &Imagen) -> Result<(), String> {
        if (i.w, i.h) != (self.ancho, self.alto) {
            return Err("un cuadro del vídeo no mide lo que los demás".into());
        }
        let b = nv12(i);
        let en = |n: u32| n as i64 * 10_000_000 / self.fps as i64;
        let mete = || -> windows::core::Result<()> {
            unsafe {
                let m = suelto::memoria(b.len() as u32)?;
                let mut p = std::ptr::null_mut();
                m.Lock(&mut p, None, None)?;
                std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
                m.Unlock()?;
                m.SetCurrentLength(b.len() as u32)?;
                let s = suelto::muestra()?;
                s.AddBuffer(&m)?;
                s.SetSampleTime(en(self.van))?;
                s.SetSampleDuration(en(self.van + 1) - en(self.van))?;
                self.escribe.WriteSample(self.pista, &s)
            }
        };
        mete().map_err(dice)?;
        self.van += 1;
        Ok(())
    }
    pub fn acaba(self) -> Result<(), String> {
        unsafe { self.escribe.Finalize() }.map_err(dice)?;
        std::fs::rename(&self.a_medias, &self.archivo).map_err(|e| e.to_string())
    }
}
impl Drop for Video {
    fn drop(&mut self) {
        // (si no ha llegado a `acaba`, no deja rastro)
        unsafe {
            let _ = self.escribe.Flush(self.pista);
        }
        if self.a_medias.exists() && std::fs::remove_file(&self.a_medias).is_err() {
            // (Windows aún lo tiene cogido: se suelta al irse el escritor)
            let p = self.a_medias.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let _ = std::fs::remove_file(p);
            });
        }
    }
}

/// El color como lo guarda el vídeo: la luz a cada píxel y el tono cada dos (BT.709).
fn nv12(i: &Imagen) -> Vec<u8> {
    let (w, h) = (i.w as usize, i.h as usize);
    let mut b = Vec::with_capacity(w * h * 3 / 2);
    b.extend(i.rgba.chunks_exact(4).map(|p| (16.5 + 0.182586 * p[0] as f32 + 0.614231 * p[1] as f32 + 0.062007 * p[2] as f32) as u8));
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut s = [0.0f32; 3];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let q = ((y + dy) * w + x + dx) * 4;
                (0..3).for_each(|k| s[k] += i.rgba[q + k] as f32 / 4.0);
            }
            b.push((128.5 - 0.100644 * s[0] - 0.338572 * s[1] + 0.439216 * s[2]) as u8);
            b.push((128.5 + 0.439216 * s[0] - 0.398942 * s[1] - 0.040274 * s[2]) as u8);
        }
    }
    b
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn los_colores_del_video() {
        let i = |c: [u8; 3]| Imagen { w: 2, h: 2, rgba: [c[0], c[1], c[2], 255].repeat(4) };
        assert_eq!(nv12(&i([255, 255, 255])), [235, 235, 235, 235, 128, 128]);
        assert_eq!(nv12(&i([0, 0, 0])), [16, 16, 16, 16, 128, 128]);
        let r = nv12(&i([255, 0, 0]));
        assert!(r[0] == 63 && r[5] == 240, "{r:?}");
    }
    /// Lo lee Windows otra vez: mide lo que debe, dura lo que debe y el color es el que era.
    #[test]
    fn se_puede_volver_a_leer() {
        let p = std::env::temp_dir().join(format!("video ñ {}.mp4", std::process::id()));
        let mut v = match Video::nuevo(&p, 320, 180, 30) {
            Err(e) if e == SIN_CODIFICADOR => return,
            v => v.unwrap(),
        };
        let cuadro = |n: u32| {
            let i = image::RgbaImage::from_fn(320, 180, |x, _| if x < 160 { image::Rgba([210, 90, 40, 255]) } else { image::Rgba([30, 60 + n as u8, 160, 255]) });
            Imagen { w: 320, h: 180, rgba: i.into_raw() }
        };
        (0..45).for_each(|n| v.suma(&cuadro(n)).unwrap());
        assert!(!p.exists(), "a medias ya ocupa su sitio");
        v.acaba().unwrap();
        let _mf = Encendido::nuevo().unwrap();
        let (cuadros, medio) = unsafe {
            let r = MFCreateSourceReaderFromURL(&HSTRING::from(p.as_path()), None).unwrap();
            let t = MFCreateMediaType().unwrap();
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).unwrap();
            t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12).unwrap();
            let s = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
            r.SetCurrentMediaType(s, None, &t).unwrap();
            assert_eq!(r.GetCurrentMediaType(s).unwrap().GetUINT64(&MF_MT_FRAME_SIZE).unwrap() >> 32, 320);
            let (mut n, mut medio) = (0, vec![]);
            loop {
                let (mut que, mut m) = (0, None);
                r.ReadSample(s, 0, None, Some(&mut que), None, Some(&mut m)).unwrap();
                if let Some(m) = m {
                    n += 1;
                    let b = m.ConvertToContiguousBuffer().unwrap();
                    let (mut q, mut largo) = (std::ptr::null_mut(), 0);
                    b.Lock(&mut q, None, Some(&mut largo)).unwrap();
                    medio = std::slice::from_raw_parts(q, largo as usize).to_vec();
                    b.Unlock().unwrap();
                }
                if que & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break (n, medio);
                }
            }
        };
        let quiere = nv12(&cuadro(44));
        assert_eq!(cuadros, 45);
        for x in [40, 280] {
            assert!(medio[90 * 320 + x].abs_diff(quiere[90 * 320 + x]) <= 4, "{} {}", medio[90 * 320 + x], quiere[90 * 320 + x]);
        }
        std::fs::remove_file(p).unwrap();
        // dejado a medias, no queda nada
        let p = std::env::temp_dir().join(format!("video a medias {}.mp4", std::process::id()));
        let mut v = Video::nuevo(&p, 320, 180, 30).unwrap();
        v.suma(&cuadro(0)).unwrap();
        let resto = v.a_medias.clone();
        drop(v);
        std::thread::sleep(std::time::Duration::from_millis(900));
        assert!(!p.exists() && !resto.exists());
    }
}
