use crate::backends::metal::present::DirectScanoutKey;
use crate::backends::metal::present::cacheable_scanout_error;
use crate::cmm::cmm_description::ColorDescriptionId;
use crate::cmm::cmm_render_intent::RenderIntent;
use crate::utils::object_registry::ObjectRegistry;
use crate::video::dmabuf::DmaBufId;
use crate::video::drm::DrmCrtc;
use crate::video::drm::DrmError;
use crate::video::drm::DrmPlane;
use jay_algorithms::oserror::OsError;
use uapi::c;

#[test]
fn rejection_is_specific_to_destination() {
    let cache = ObjectRegistry::with_cache(32);
    let key = DirectScanoutKey {
        dma_buf_id: DmaBufId::from_raw(1),
        plane: DrmPlane(1),
        crtc: DrmCrtc(2),
        crtc_x: 0,
        crtc_y: 0,
        crtc_width: 1280,
        crtc_height: 720,
        src: ColorDescriptionId::from_raw(1),
        dst: ColorDescriptionId::from_raw(1),
        intent: RenderIntent::Perceptual,
        gamma_lut: None,
        has_cursor_plane: false,
        use_plane_color_pipelines: false,
    };
    cache.insert(key, ());
    assert!(cache.get(&key).is_some());
    for changed in [
        DirectScanoutKey { crtc_x: 1, ..key },
        DirectScanoutKey { crtc_y: 1, ..key },
        DirectScanoutKey {
            crtc_width: 1920,
            ..key
        },
        DirectScanoutKey {
            crtc_height: 1080,
            ..key
        },
    ] {
        assert!(cache.get(&changed).is_none());
    }
}

#[test]
fn cache_unsupported_imports() {
    for error in [
        DrmError::UnsupportedModifier(1),
        DrmError::GemHandle(OsError(c::EINVAL)),
        DrmError::GemHandle(OsError(c::EOPNOTSUPP)),
        DrmError::AddFb(OsError(c::EINVAL)),
        DrmError::AddFb(OsError(c::ERANGE)),
        DrmError::AddFb(OsError(c::EOPNOTSUPP)),
    ] {
        assert!(cacheable_scanout_error(&error), "{error:?}");
    }
}

#[test]
fn retry_transient_failures() {
    for errno in [
        c::ENOMEM,
        c::ENOSPC,
        c::EBUSY,
        c::EINTR,
        c::EAGAIN,
        c::EACCES,
    ] {
        for error in [
            DrmError::GemHandle(OsError(errno)),
            DrmError::AddFb(OsError(errno)),
            DrmError::Atomic(OsError(errno)),
        ] {
            assert!(!cacheable_scanout_error(&error), "{error:?}");
        }
    }
}

#[test]
fn only_cache_atomic_invalid_argument() {
    let atomic = |errno| DrmError::Atomic(OsError(errno));
    assert!(cacheable_scanout_error(&atomic(c::EINVAL)));
    assert!(!cacheable_scanout_error(&atomic(c::ERANGE)));
    assert!(!cacheable_scanout_error(&atomic(c::EOPNOTSUPP)));
}
