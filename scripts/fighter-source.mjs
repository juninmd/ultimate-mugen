const PRIVATE_URL = 'https://api.github.com/repos', PUBLIC_URL = 'https://raw.githubusercontent.com';
const REPOSITORY = /^[A-Za-z0-9-]+\/[A-Za-z0-9._-]+$/, TOKEN = /^[A-Za-z0-9_]+$/;
const ATTEMPTS = 3;

class Refused extends Error {}

export function sourceOf(env = process.env) {
  const repository = env.UME_FIGHTERS_REPO?.trim(), token = env.UME_FIGHTERS_TOKEN?.trim() || undefined;
  if (!repository) return undefined;
  if (!REPOSITORY.test(repository)) throw new Error('UME_FIGHTERS_REPO must look like owner/name');
  if (token && !TOKEN.test(token)) throw new Error('UME_FIGHTERS_TOKEN has characters that no GitHub token has');
  return { repository, token };
}

export function requestFor({ repository, token }, commit, file) {
  const path = file.split('/').map(encodeURIComponent).join('/');
  if (!token) return { url: `${PUBLIC_URL}/${repository}/${commit}/${path}`, headers: {} };
  return {
    url: `${PRIVATE_URL}/${repository}/contents/${path}?ref=${commit}`,
    headers: { accept: 'application/vnd.github.raw+json', authorization: `Bearer ${token}`, 'user-agent': 'ultimate-mugen-build', 'x-github-api-version': '2022-11-28' },
  };
}

function refusal(status, token) {
  if (status >= 300 && status < 400) return 'GitHub answered with a redirect, which is never followed';
  if (status === 401) return 'GitHub refused UME_FIGHTERS_TOKEN: it expired, was revoked or was pasted wrong';
  if (status === 403) return token ? 'UME_FIGHTERS_TOKEN has no permission: it needs Contents read-only on the fighter repository' : 'GitHub denied the download';
  if (status === 404) return token ? 'not found: UME_FIGHTERS_TOKEN must include the fighter repository, and the pinned commit must exist there' : 'not found: a private fighter repository needs UME_FIGHTERS_TOKEN';
  return undefined;
}

async function attempt({ url, headers }, token) {
  const response = await fetch(url, { headers, redirect: 'manual', signal: AbortSignal.timeout(60_000) });
  if (response.ok) return Buffer.from(await response.arrayBuffer());
  const limited = response.status === 403 && response.headers.get('x-ratelimit-remaining') === '0';
  const reason = limited ? undefined : refusal(response.status, token);
  if (reason) throw new Refused(reason);
  throw new Error(limited ? 'GitHub API rate limit reached' : `HTTP ${response.status}`);
}

export async function download(source, commit, file, pause = ms => new Promise(done => setTimeout(done, ms))) {
  const request = requestFor(source, commit, file);
  for (let tries = 1; ; tries++) {
    try {
      return await attempt(request, source.token);
    } catch (error) {
      if (error instanceof Refused || tries === ATTEMPTS) throw new Error(`${file}: ${error.cause?.message ?? error.message}`);
      await pause(tries * 1000);
    }
  }
}
