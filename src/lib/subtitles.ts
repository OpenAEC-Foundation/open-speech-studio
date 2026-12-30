export interface TimedSegment { start_ms: number; end_ms: number; text: string }
export function subtitleText(segments: TimedSegment[] | null | undefined, format: "srt" | "vtt", mediaDuration: number | null | undefined): string {
  if (!segments?.length || !Number.isSafeInteger(mediaDuration) || mediaDuration! <= 0) throw new Error("Media timestamps are unavailable");
  let previousEnd = 0;
  const timestamp = (ms: number) => {
    const hours = Math.floor(ms / 3600000), minutes = Math.floor(ms / 60000) % 60, seconds = Math.floor(ms / 1000) % 60;
    return `${String(hours).padStart(2,"0")}:${String(minutes).padStart(2,"0")}:${String(seconds).padStart(2,"0")}${format === "srt" ? "," : "."}${String(ms % 1000).padStart(3,"0")}`;
  };
  const cues = segments.map((segment,index) => {
    const {start_ms:start,end_ms:end,text} = segment;
    if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start < previousEnd || end <= start || end > mediaDuration! || !text.trim()) throw new Error("Invalid media timestamps");
    previousEnd = end;
    return `${index + 1}\n${timestamp(start)} --> ${timestamp(end)}\n${text.replace(/\s+/gu," ").trim()}\n`;
  });
  return (format === "vtt" ? "WEBVTT\n\n" : "") + cues.join("\n");
}
