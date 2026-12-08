// r[verify motion_twos.mounted.default_off]
// r[verify motion_twos.mounted.pose_count]
// r[verify motion_twos.mounted.reduced_motion]
// Encoded-frame sampling is the standalone `browser-motion-frames` tooling
// primitive: an accessibility tree can never be substituted by pixels, and
// this scenario never feeds the AX fixture capture.
use browser_motion_frames::Clip as FrameClip;

const MOTION_STORIES: [&str; 8] = [
    "dialog",
    "popover",
    "menu",
    "tooltip",
    "tabs",
    "accordion",
    "toast",
    "slider",
];
const MOTION_DIRECTIONS: [&str; 2] = ["enter", "exit"];
const MOTION_STAGE_WIDTH: i64 = 72;
const MOTION_STAGE_HEIGHT: i64 = 48;

fn validate_mounted_motion(cdp: &mut Cdp) -> Result<Value, String> {
    wait_mounted_motion(
        cdp,
        "document.querySelector('#mounted-motion-runtime-fixture')?.dataset.mountedMotionReady === 'true'",
    )?;
    let fps = evaluate_mounted_motion(
        cdp,
        "Number(document.querySelector('#mounted-motion-runtime-fixture')?.dataset.motionPoseClockFps)",
    )?;
    if fps.as_u64() != Some(12) {
        return Err(format!("mounted-motion.clock-fps-mismatch:{fps}"));
    }
    let story_count = evaluate_mounted_motion(
        cdp,
        "Number(document.querySelector('#mounted-motion-runtime-fixture')?.dataset.motionStoryCount)",
    )?;
    if story_count.as_u64() != Some(8) {
        return Err(format!("mounted-motion.story-count-mismatch:{story_count}"));
    }
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({
            "width": 800,
            "height": 600,
            "deviceScaleFactor": 1,
            "mobile": false,
            "screenWidth": 800,
            "screenHeight": 600,
        }),
    )?;
    settle_mounted_motion(cdp)?;

    let mut stories = serde_json::Map::new();
    let mut popover_default_hash: Option<String> = None;
    let mut settled_hash: Option<String> = None;
    for story in MOTION_STORIES {
        let mut enter_poses = 0_u64;
        let mut exit_poses = 0_u64;
        let mut enter_frame_hashes = Vec::new();
        let mut exit_frame_hashes = Vec::new();
        for direction in MOTION_DIRECTIONS {
            if direction == "enter" {
                let (declared, default_hash) =
                    motion_default_settles(cdp, story, direction, &mut popover_default_hash)?;
                enter_poses = declared;
                observe_settled_frame(&mut settled_hash, &default_hash)?;
            } else {
                let (declared, default_hash) =
                    motion_default_settles(cdp, story, direction, &mut popover_default_hash)?;
                exit_poses = declared;
                observe_settled_frame(&mut settled_hash, &default_hash)?;
            }
            let reduced_hash = motion_reduced_settles(cdp, story, direction)?;
            observe_settled_frame(&mut settled_hash, &reduced_hash)?;
            let selector = motion_selector(story, "on-twos", direction);
            let facts = place_motion_stage(cdp, &selector)?;
            let clip = motion_clip(&facts)?;
            if clip.width as i64 != MOTION_STAGE_WIDTH || clip.height as i64 != MOTION_STAGE_HEIGHT
            {
                return Err(format!(
                    "mounted-motion.stage-size-mismatch:{story}:{direction}"
                ));
            }
            let declared = facts["count"]
                .as_u64()
                .ok_or_else(|| "mounted-motion.pose-count-missing".to_string())?;
            if facts["duration"].as_u64() != Some(declared * 1_000 / 12) {
                return Err(format!(
                    "mounted-motion.declared-duration-mismatch:{story}:{direction}"
                ));
            }
            let samples = motion_samples(cdp, &selector)?;
            let boundaries = samples
                .iter()
                .filter(|sample| sample["phase"].as_str() == Some("boundary"))
                .collect::<Vec<_>>();
            if boundaries.len() as u64 != declared {
                return Err(format!(
                    "mounted-motion.declared-boundary-mismatch:{story}:{direction}"
                ));
            }
            let mut frame_hashes = Vec::new();
            for boundary in boundaries {
                let index = boundary["index"]
                    .as_u64()
                    .ok_or_else(|| "mounted-motion.pose-index-missing".to_string())?;
                let boundary_hash =
                    motion_sample_frame_hash(cdp, &selector, Some(index), "boundary", boundary)?;
                let mid = samples
                    .iter()
                    .find(|sample| {
                        sample["phase"].as_str() == Some("mid")
                            && sample["index"].as_u64() == Some(index)
                    })
                    .ok_or_else(|| {
                        format!("mounted-motion.mid-sample-missing:{story}:{direction}:{index}")
                    })?;
                let mid_hash = motion_sample_frame_hash(cdp, &selector, Some(index), "mid", mid)?;
                if boundary_hash != mid_hash {
                    return Err(format!(
                        "mounted-motion.hold-unstable:{story}:{direction}:{index}"
                    ));
                }
                frame_hashes.push(Value::String(boundary_hash));
            }
            let end = samples
                .iter()
                .find(|sample| sample["phase"].as_str() == Some("end"))
                .ok_or_else(|| format!("mounted-motion.end-sample-missing:{story}:{direction}"))?;
            let end_hash = motion_sample_frame_hash(cdp, &selector, None, "end", end)?;
            let settled = settled_hash
                .as_deref()
                .ok_or_else(|| "mounted-motion.settled-reference-missing".to_string())?;
            if end_hash != settled {
                return Err(format!(
                    "mounted-motion.direction-does-not-settle:{story}:{direction}"
                ));
            }
            let distinct = frame_hashes
                .iter()
                .filter_map(Value::as_str)
                .collect::<BTreeSet<_>>()
                .len();
            if distinct as u64 != declared {
                return Err(format!(
                    "mounted-motion.distinct-pose-mismatch:{story}:{direction}:{distinct}:{declared}"
                ));
            }
            let after = place_motion_stage(cdp, &selector)?;
            if motion_clip(&after)? != clip {
                return Err(format!(
                    "mounted-motion.stage-geometry-shifted:{story}:{direction}"
                ));
            }
            if direction == "enter" {
                enter_frame_hashes = frame_hashes;
            } else {
                exit_frame_hashes = frame_hashes;
            }
        }
        let mut facts = serde_json::Map::new();
        facts.insert("enter_poses".to_string(), json!(enter_poses));
        facts.insert("exit_poses".to_string(), json!(exit_poses));
        facts.insert("enter_frame_hashes".to_string(), json!(enter_frame_hashes));
        facts.insert("exit_frame_hashes".to_string(), json!(exit_frame_hashes));
        facts.insert("default_settled".to_string(), json!("pass"));
        facts.insert("reduced_settled".to_string(), json!("pass"));
        facts.insert("hold_stable".to_string(), json!("pass"));
        facts.insert("settles".to_string(), json!("pass"));
        stories.insert(story.to_string(), Value::Object(facts));
    }

    let popover_default_hash = popover_default_hash
        .ok_or_else(|| "mounted-motion.isolation-reference-missing".to_string())?;
    let selector = motion_selector("popover", "default", "enter");
    let facts = place_motion_stage(cdp, &selector)?;
    let after_hash = motion_frame_hash(cdp, motion_clip(&facts)?)?;
    let settled = settled_hash
        .as_deref()
        .ok_or_else(|| "mounted-motion.settled-reference-missing".to_string())?;
    if after_hash != settled {
        return Err("mounted-motion.isolation-frame-drifted".to_string());
    }
    if after_hash != popover_default_hash {
        return Err("mounted-motion.treatment-leaked-into-other-story".to_string());
    }

    Ok(json!({
        "schema": "rats.motion-twos.browser.v1",
        "scenario": "motion-twos.default-off-on-twos-reduced.v1",
        "target": "meteorite.chromium-linux",
        "adapter": "met-widgets-mounted-motion.v1",
        "delivery": "browser-automation",
        "frame_hash_algorithm": "blake3",
        "frame_encoding": "png",
        "pose_clock_fps": 12,
        "story_count": 8,
        "default_off_settled": "pass",
        "on_twos_pose_count": "pass",
        "on_twos_hold_stable": "pass",
        "reduced_motion_settled": "pass",
        "layout_stable": "pass",
        "story_isolation": "pass",
        "stage_width_px": MOTION_STAGE_WIDTH,
        "stage_height_px": MOTION_STAGE_HEIGHT,
        "stories": stories,
    }))
}

/// Checks one default mount: every sampled clock value holds the settled end
/// state, and returns the declared pose count for the direction.
fn motion_default_settles(
    cdp: &mut Cdp,
    story: &str,
    direction: &str,
    popover_reference: &mut Option<String>,
) -> Result<(u64, String), String> {
    let selector = motion_selector(story, "default", direction);
    let facts = place_motion_stage(cdp, &selector)?;
    if facts["treatment"].as_str() != Some("host-default")
        || facts["reduced"].as_str() != Some("no")
        || facts["index"].as_str() != Some("settled")
    {
        return Err(format!(
            "mounted-motion.default-state-mismatch:{story}:{direction}"
        ));
    }
    let count = facts["count"]
        .as_u64()
        .ok_or_else(|| "mounted-motion.default-count-missing".to_string())?;
    let initial_hash = settled_frame_hash(cdp, motion_clip(&facts)?)?;
    if story == "popover" && direction == "enter" {
        *popover_reference = Some(initial_hash.clone());
    }
    let samples = motion_samples(cdp, &selector)?;
    let first = samples
        .iter()
        .find(|sample| sample["phase"].as_str() == Some("boundary"))
        .ok_or_else(|| format!("mounted-motion.default-boundary-missing:{story}:{direction}"))?;
    let first_hash = motion_sample_frame_hash(cdp, &selector, None, "boundary", first)?;
    if first_hash != initial_hash {
        return Err(format!(
            "mounted-motion.default-clock-mutated-pose:{story}:{direction}"
        ));
    }
    let end = samples
        .iter()
        .find(|sample| sample["phase"].as_str() == Some("end"))
        .ok_or_else(|| format!("mounted-motion.default-end-missing:{story}:{direction}"))?;
    let end_hash = motion_sample_frame_hash(cdp, &selector, None, "end", end)?;
    if end_hash != initial_hash {
        return Err(format!(
            "mounted-motion.default-did-not-settle:{story}:{direction}"
        ));
    }
    Ok((count, initial_hash))
}

/// Checks one reduced-motion mount: it renders the settled end state at the
/// start and after the declared duration.
fn motion_reduced_settles(cdp: &mut Cdp, story: &str, direction: &str) -> Result<String, String> {
    let selector = motion_selector(story, "reduced", direction);
    let facts = place_motion_stage(cdp, &selector)?;
    if facts["treatment"].as_str() != Some("instant")
        || facts["reduced"].as_str() != Some("yes")
        || facts["index"].as_str() != Some("settled")
    {
        return Err(format!(
            "mounted-motion.reduced-state-mismatch:{story}:{direction}"
        ));
    }
    let initial_hash = settled_frame_hash(cdp, motion_clip(&facts)?)?;
    let samples = motion_samples(cdp, &selector)?;
    let first = samples
        .iter()
        .find(|sample| sample["phase"].as_str() == Some("boundary"))
        .ok_or_else(|| format!("mounted-motion.reduced-boundary-missing:{story}:{direction}"))?;
    let first_hash = motion_sample_frame_hash(cdp, &selector, None, "boundary", first)?;
    if first_hash != initial_hash {
        return Err(format!(
            "mounted-motion.reduced-clock-mutated-pose:{story}:{direction}"
        ));
    }
    let end = samples
        .iter()
        .find(|sample| sample["phase"].as_str() == Some("end"))
        .ok_or_else(|| format!("mounted-motion.reduced-end-missing:{story}:{direction}"))?;
    let end_hash = motion_sample_frame_hash(cdp, &selector, None, "end", end)?;
    if end_hash != initial_hash {
        return Err(format!(
            "mounted-motion.reduced-did-not-settle:{story}:{direction}"
        ));
    }
    Ok(initial_hash)
}

fn observe_settled_frame(reference: &mut Option<String>, frame_hash: &str) -> Result<(), String> {
    match reference {
        None => {
            *reference = Some(frame_hash.to_string());
            Ok(())
        }
        Some(expected) if expected == frame_hash => Ok(()),
        Some(_) => Err("mounted-motion.settled-frame-mismatch".to_string()),
    }
}

/// Clicks one declared sample, waits for the caller-owned clock and sampled
/// pose to commit, drains the paint queue, and hashes the stage clip.
fn motion_sample_frame_hash(
    cdp: &mut Cdp,
    selector: &str,
    index: Option<u64>,
    phase: &str,
    sample: &Value,
) -> Result<String, String> {
    let clock = sample["clock"]
        .as_u64()
        .ok_or_else(|| "mounted-motion.sample-clock-missing".to_string())?;
    let expected = sample["expected"]
        .as_str()
        .ok_or_else(|| "mounted-motion.sample-expected-missing".to_string())?;
    let index_condition = index.map_or_else(
        || "true".to_string(),
        |index| format!("Number(candidate.getAttribute('data-motion-sample-index'))==={index}"),
    );
    let phase_expression =
        serde_json::to_string(phase).map_err(|_| "mounted-motion.phase-invalid".to_string())?;
    let selector_expression = serde_json::to_string(selector)
        .map_err(|_| "mounted-motion.selector-invalid".to_string())?;
    let clicked = evaluate_mounted_motion(
        cdp,
        &format!(
            "(()=>{{const mount=document.querySelector({selector_expression});if(!mount)return 'mount-missing';const buttons=[...mount.querySelectorAll('[data-motion-sample-phase]')];const button=buttons.find(candidate=>candidate.getAttribute('data-motion-sample-phase')==={phase_expression}&&({index_condition}));if(!button)return 'sample-missing';button.click();return 'clicked';}})()"
        ),
    )?;
    if clicked.as_str() != Some("clicked") {
        return Err(format!("mounted-motion.sample-click-failed:{clicked}"));
    }
    let expected_expression = serde_json::to_string(expected)
        .map_err(|_| "mounted-motion.expected-invalid".to_string())?;
    wait_mounted_motion(
        cdp,
        &format!(
            "(()=>{{const el=document.querySelector({selector_expression});return el?.getAttribute('data-motion-clock-ms')==='{clock}'&&el?.getAttribute('data-motion-pose-index')==={expected_expression};}})()"
        ),
    )?;
    settle_mounted_motion(cdp)?;
    let facts = motion_facts(cdp, selector)?;
    motion_frame_hash(cdp, motion_clip(&facts)?)
}

fn motion_selector(story: &str, state: &str, direction: &str) -> String {
    format!(
        "[data-motion-story=\"{story}\"][data-motion-state=\"{state}\"][data-motion-direction=\"{direction}\"]"
    )
}

fn place_motion_stage(cdp: &mut Cdp, selector: &str) -> Result<Value, String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-motion.selector-invalid".to_string())?;
    let result = evaluate_mounted_motion(
        cdp,
        &format!(
            "(()=>{{const el=document.querySelector({selector});if(!el)return null;const stage=el.querySelector('[data-motion-stage]');if(!stage)return null;stage.scrollIntoView({{block:'center',behavior:'instant'}});const r=stage.getBoundingClientRect();return {{clock:Number(el.getAttribute('data-motion-clock-ms')),index:el.getAttribute('data-motion-pose-index'),count:Number(el.getAttribute('data-motion-pose-count')),duration:Number(el.getAttribute('data-motion-duration-ms')),treatment:el.getAttribute('data-motion-treatment'),reduced:el.getAttribute('data-motion-reduced-motion'),fps:Number(el.getAttribute('data-motion-clock-fps')),clip:{{x:Math.round(r.left+window.scrollX),y:Math.round(r.top+window.scrollY),width:Math.round(r.width),height:Math.round(r.height)}}}};}})()",
        ),
    )?;
    if !result.is_object() {
        return Err(format!("mounted-motion.mount-missing:{selector}"));
    }
    settle_mounted_motion(cdp)?;
    Ok(result)
}

fn motion_facts(cdp: &mut Cdp, selector: &str) -> Result<Value, String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-motion.selector-invalid".to_string())?;
    let result = evaluate_mounted_motion(
        cdp,
        &format!(
            "JSON.stringify((()=>{{const el=document.querySelector({selector});if(!el)return null;const stage=el.querySelector('[data-motion-stage]');if(!stage)return null;const r=stage.getBoundingClientRect();return {{clock:Number(el.getAttribute('data-motion-clock-ms')),index:el.getAttribute('data-motion-pose-index'),count:Number(el.getAttribute('data-motion-pose-count')),duration:Number(el.getAttribute('data-motion-duration-ms')),treatment:el.getAttribute('data-motion-treatment'),reduced:el.getAttribute('data-motion-reduced-motion'),fps:Number(el.getAttribute('data-motion-clock-fps')),clip:{{x:Math.round(r.left+window.scrollX),y:Math.round(r.top+window.scrollY),width:Math.round(r.width),height:Math.round(r.height)}}}};}})())"
        ),
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-motion.facts-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-motion.facts-invalid".to_string())
}

fn motion_samples(cdp: &mut Cdp, selector: &str) -> Result<Vec<Value>, String> {
    let selector = serde_json::to_string(selector)
        .map_err(|_| "mounted-motion.selector-invalid".to_string())?;
    let result = evaluate_mounted_motion(
        cdp,
        &format!(
            "JSON.stringify([...document.querySelector({selector}).querySelectorAll('[data-motion-sample-phase]')].map(button=>({{index:Number(button.getAttribute('data-motion-sample-index')),phase:button.getAttribute('data-motion-sample-phase'),clock:Number(button.getAttribute('data-motion-sample-clock-ms')),expected:button.getAttribute('data-motion-sample-expected-index')}})))"
        ),
    )?;
    let text = result
        .as_str()
        .ok_or_else(|| "mounted-motion.samples-missing".to_string())?;
    serde_json::from_str(text).map_err(|_| "mounted-motion.samples-invalid".to_string())
}

fn motion_clip(facts: &Value) -> Result<FrameClip, String> {
    let clip = &facts["clip"];
    Ok(FrameClip {
        x: motion_coordinate(clip, "x")?,
        y: motion_coordinate(clip, "y")?,
        width: motion_coordinate(clip, "width")?,
        height: motion_coordinate(clip, "height")?,
    })
}

fn motion_coordinate(clip: &Value, key: &str) -> Result<i32, String> {
    let value = clip[key]
        .as_i64()
        .ok_or_else(|| format!("mounted-motion.clip-coordinate-missing:{key}"))?;
    i32::try_from(value).map_err(|_| format!("mounted-motion.clip-coordinate-overflow:{key}"))
}

fn motion_frame_hash(cdp: &mut Cdp, clip: FrameClip) -> Result<String, String> {
    browser_motion_frames::frame_hash(clip, |method, params| cdp.call(method, params))
}

/// Captures until three consecutive frames are identical, so a mount-time
/// transition or late paint cannot become the reference frame on a busier
/// combined fixture page.
fn settled_frame_hash(cdp: &mut Cdp, clip: FrameClip) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut previous = String::new();
    let mut stable = 0_u8;
    loop {
        settle_mounted_motion(cdp)?;
        thread::sleep(Duration::from_millis(50));
        let current = motion_frame_hash(cdp, clip)?;
        if current == previous {
            stable = stable.saturating_add(1);
            if stable >= 2 {
                return Ok(current);
            }
        } else {
            stable = 0;
            previous = current;
        }
        if Instant::now() >= deadline {
            return Err("mounted-motion.frame-did-not-settle".to_string());
        }
    }
}

fn evaluate_mounted_motion(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-motion.evaluation-failed".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn wait_mounted_motion(cdp: &mut Cdp, expression: &str) -> Result<(), String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if evaluate_mounted_motion(cdp, expression)? == Value::Bool(true) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("mounted-motion.marker-timeout:{expression}"))
}

fn settle_mounted_motion(cdp: &mut Cdp) -> Result<(), String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({
            "expression": "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            "awaitPromise": true,
            "returnByValue": true
        }),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("mounted-motion.frame-settle-failed".to_string());
    }
    Ok(())
}
