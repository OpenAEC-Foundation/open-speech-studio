export interface ReleaseInfo { version: string; publishedAt: string; url: string }
const endpoint = "https://api.github.com/repos/OpenAEC-Foundation/open-speech-studio/releases/latest";
export function compareVersions(a: string, b: string): number {
  const parse = (value: string) => {
    if (!/^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(value)) throw new Error("Unsupported release version");
    const parts = value.replace(/^v/, "").split(".").map(Number);
    if (!parts.every(Number.isSafeInteger)) throw new Error("Unsupported release version");
    return parts;
  };
  const left=parse(a), right=parse(b);
  for (let i=0;i<3;i++) if (left[i]!==right[i]) return left[i]>right[i]?1:-1;
  return 0;
}
export async function latestRelease(force = false): Promise<ReleaseInfo> {
  const key="oss_release_check_v1";
  if (!force) {
    try {
      const cached=JSON.parse(localStorage.getItem(key)||"null");
      if (cached && Date.now()>=cached.checkedAt && Date.now()-cached.checkedAt<86400000) {
        compareVersions(cached.version,cached.version);
        return { version:cached.version,publishedAt:cached.publishedAt,url:`https://github.com/OpenAEC-Foundation/open-speech-studio/releases/tag/v${cached.version}` };
      }
    } catch { /* Missing/blocked storage never prevents a manual check. */ }
  }
  const response=await fetch(endpoint,{credentials:"omit",referrerPolicy:"no-referrer",signal:AbortSignal.timeout(10000),headers:{Accept:"application/vnd.github+json"}});
  if (!response.ok) throw new Error(`GitHub release check: HTTP ${response.status}`);
  const data=await response.json();
  if (data.draft || data.prerelease || typeof data.tag_name!=="string") throw new Error("No stable release metadata");
  compareVersions(data.tag_name,data.tag_name);
  const version=data.tag_name.replace(/^v/, "");
  const release={version,publishedAt:String(data.published_at||""),url:`https://github.com/OpenAEC-Foundation/open-speech-studio/releases/tag/v${version}`};
  try { localStorage.setItem(key,JSON.stringify({...release,checkedAt:Date.now()})); } catch {}
  return release;
}
