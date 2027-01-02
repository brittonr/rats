//! Exported JNI callbacks invoked by Android's MainActivity, AudioService, and AudioPackImport.

use std::path::Path;

use crate::Message;
use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};

use super::mailbox::{BRIDGE, WindowFold, audio_result};

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeOpenNarration(_env: JNIEnv, _class: JClass) {
    audio_result(Message::OpenNarration);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeNightMode(
    _env: JNIEnv,
    _class: JClass,
    dark: jboolean,
) {
    BRIDGE.set_night_mode(dark != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeAnimationsEnabled(
    _env: JNIEnv, _class: JClass, enabled: jboolean,
) {
    BRIDGE.set_animations_enabled(enabled != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeFoldAngle(
    _env: JNIEnv,
    _class: JClass,
    degrees: jfloat,
) {
    BRIDGE.set_fold_angle(degrees);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeWindowFold(
    _env: JNIEnv, _class: JClass, width: jint, height: jint, vertical: jboolean, start: jint, end: jint,
) {
    let fold = WindowFold::from_metrics(width, height, vertical != 0, start, end);
    BRIDGE.set_window_fold(fold);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeVolume(
    _env: JNIEnv,
    _class: JClass,
    up: jboolean,
) -> jboolean {
    jboolean::from(BRIDGE.request_volume(up != 0))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeBack(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    jboolean::from(BRIDGE.request_back())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeFolderChosen(
    mut env: JNIEnv,
    _class: JClass,
    tree: JString,
    name: JString,
) {
    let tree: String = env.get_string(&tree).map(Into::into).unwrap_or_default();
    let name: String = env.get_string(&name).map(Into::into).unwrap_or_default();
    crate::sync_source::queue_folder_chosen(tree, name);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeTextResult(
    mut env: JNIEnv,
    _class: JClass,
    id: JString,
    text: JString,
) {
    let id: String = env.get_string(&id).map(Into::into).unwrap_or_default();
    let text: String = env.get_string(&text).map(Into::into).unwrap_or_default();
    BRIDGE.set_text_result(id, text);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeImported(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
) {
    let path: String = env.get_string(&path).map(Into::into).unwrap_or_default();
    if let Some(name) = Path::new(&path).file_name().and_then(|name| name.to_str()) {
        BRIDGE.set_imported(name.to_string());
    }
}

fn audio_request_lane(voice_switch: jboolean) -> &'static crate::pack_client::RequestLane {
    BRIDGE.audio_request_lane(voice_switch != 0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRetireChapter(
    _env: JNIEnv, _class: JClass, voice_switch: jboolean, generation: jlong,
) {
    if let Ok(generation) = u64::try_from(generation) {
        audio_request_lane(voice_switch).advance(generation);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeChapter(
    mut env: JNIEnv, _class: JClass, root: JString, request: JString, cache_only: jboolean,
    voice_switch: jboolean, generation: jlong,
) -> jstring {
    let Ok(generation) = u64::try_from(generation) else { return std::ptr::null_mut() };
    let ticket = audio_request_lane(voice_switch).ticket(generation);
    if !ticket.current() {
        return std::ptr::null_mut();
    }
    let result = (|| -> anyhow::Result<Option<String>> {
        let root: String = env.get_string(&root)?.into();
        let request: String = env.get_string(&request)?.into();
        crate::listening::prepare(Path::new(&root), &request, cache_only != 0, Some(ticket))
    })();
    if !ticket.current() {
        return std::ptr::null_mut();
    }
    let payload = match result {
        Ok(Some(chapter)) => chapter,
        Ok(None) => return std::ptr::null_mut(),
        Err(error) => serde_json::json!({
            "error": error.to_string(),
            "transport_interrupted": crate::pack_client::playback_transport_interrupted(&error),
        }).to_string(),
    };
    env.new_string(payload).map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeCheckpoint(
    mut env: JNIEnv, _class: JClass, root: JString, file: JString, revision: JString,
    spine: jint, block: jint, offset: jint, progress: jfloat, updated: jlong,
) {
    let result = (|| -> anyhow::Result<()> {
        let root: String = env.get_string(&root)?.into();
        let file: String = env.get_string(&file)?.into();
        let stamp: String = env.get_string(&revision)?.into();
        let locator = folio_engine::doc::Locator { spine: spine.try_into()?, position: folio_engine::doc::TextPosition {
            block: block.try_into()?, offset: offset.try_into()?,
        }};
        crate::listening::checkpoint(Path::new(&root), &file, &stamp, locator, progress, updated.try_into()?)
    })();
    if let Err(error) = result { log::warn!("Audio position not saved: {error}"); }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeListeningEvent(
    mut env: JNIEnv, _class: JClass, update: JString,
) {
    let Ok(update) = env.get_string(&update).map(String::from) else { return };
    let Ok(event) = serde_json::from_str(&update) else { return };
    BRIDGE.publish_listening_event(event);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeFocusDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::focus::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRouteDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::route::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeSleepDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::sleep::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeSeekDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::seek::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeVoiceDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::voice::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRolloverDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::rollover::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeMediaDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::media::media_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeBufferDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::media::buffer_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioPackImport_nativeImport(
    mut env: JNIEnv, _class: JClass, root: JString, file: JString, staging: JString,
) {
    let Ok(file) = env.get_string(&file).map(String::from) else { return };
    let result = (|| -> anyhow::Result<String> {
        let root: String = env.get_string(&root)?.into();
        let staging: String = env.get_string(&staging)?.into();
        anyhow::ensure!(crate::listening::valid_file(&file), "Invalid EPUB name");
        let root = Path::new(&root);
        crate::pack_client::import(root, &root.join("books").join(&file), Path::new(&staging))
    })();
    let note = match result {
        Ok(voice) => format!("Imported {voice}. Choose it under Voices for this book."),
        Err(error) => format!("Could not import audio: {error}"),
    };
    audio_result(Message::AudioImported { file, note });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioPackImport_nativeImportFailed(
    mut env: JNIEnv, _class: JClass, file: JString, reason: JString,
) {
    if let Ok(file) = env.get_string(&file).map(String::from)
        && let Ok(note) = env.get_string(&reason).map(String::from)
    {
        audio_result(Message::AudioImported { file, note });
    }
}

