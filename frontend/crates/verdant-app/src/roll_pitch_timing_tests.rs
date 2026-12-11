//! Displayed artifact markers follow the same authored clock as retimed PCM.
use super::*;

#[test]
fn retimed_pitch_marker_and_narrow_viewport_share_the_audible_score_clock(){
    let prefix=0.11*2f64.sqrt();
    let map=TimeMap::new(vec![0.,0.155,0.655],vec![0.,prefix,prefix+0.5]).unwrap();
    let mut hz=vec![0.;132];
    hz[31]=440.; // Native 5 ms boundary at 0.155 s: the vowel marker.
    hz[131]=880.; // A frame at the excluded verified endpoint must not draw.
    let f0=F0Track{kind:F0Kind::NativeTarget,first_frame_seconds:0.,hop_seconds:0.005,hz:hz.into()};
    let tempo=TempoMap::constant(120.);
    for onset in [0.,1.]{
        let start=onset-prefix;
        let contour=Arc::new(PitchContour::new(&f0,Some(&map)));
        let span=PitchSpan::new(start,0.655,contour.clone());
        assert!((span.end_seconds-(onset+0.5)).abs()<1e-12);
        let mut viewport=Viewport::default();
        viewport.start_tick=tempo.tick_at(onset-0.0001);
        viewport.px_per_tick=2.;
        viewport.width=tempo.tick_at(0.0002)*viewport.px_per_tick;
        let points=contour.points(start,span.end_seconds,onset-0.0001,onset+0.0001,&tempo,viewport).flatten().collect::<Vec<_>>();
        assert_eq!(points.len(),1,"a narrow viewport around the authored beat must retain its mapped vowel marker");
        let beat_x=viewport.tick_to_x(tempo.tick_at(onset));
        assert!((points[0].0-beat_x).abs()<1e-9,"the displayed vowel must not retain the old 0.155 s acoustic boundary");
        assert!(points[0].0>=0.&&points[0].0<=viewport.width);

        let mut spans=PitchSpans{spans:vec![span],max_end:Vec::new()};spans.index();
        let mut visible=0;
        spans.visit_visible(onset+0.4998,onset+0.4999,|_|visible+=1);
        assert_eq!(visible,1,"the raw 0.655 s endpoint must not cull the final authored PCM interval");
        let all=contour.points(start,onset+0.5,start,onset+0.5,&tempo,viewport).flatten().collect::<Vec<_>>();
        assert_eq!(all.len(),1,"the verified endpoint is exclusive, even when F0 contains a voiced tail marker");

        let legacy=Arc::new(PitchContour::new(&f0,None));
        let legacy_span=PitchSpan::new(start,0.655,legacy.clone());
        assert_eq!(legacy_span.end_seconds,start+0.655);
        let raw_marker=start+0.155;
        let points=legacy.points(start,legacy_span.end_seconds,raw_marker-0.0001,raw_marker+0.0001,&tempo,viewport).flatten().collect::<Vec<_>>();
        assert_eq!(points.len(),1);
        assert!((points[0].0-viewport.tick_to_x(tempo.tick_at(raw_marker))).abs()<1e-9,"an untraced legacy contour keeps the audible raw clock");
    }
}
