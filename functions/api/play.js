export async function onRequestPost({ request, env }) {
    const origin = request.headers.get("origin") || "";
    if (!origin.includes("localhost") && !origin.includes("faycal-beghalia.dev")) {
        return new Response("Forbidden", { status: 403 });
    }

    const body = await request.json().catch(() => {});
    let name = body?.name;
    if (!name) {
        return new Response("Bad Request", { status: 400 });
    }

    name = name.toLowerCase().replace(/[^a-z0-9]/g, "_");

    const totalSessions = parseInt(await env.STATS.get("stats:sessions:total") || "0", 10) + 1;
    const gameSessions = parseInt(await env.STATS.get(`stats:sessions:${name}`) || "0", 10) + 1;
    await env.STATS.put("stats:sessions:total", totalSessions.toString());
    await env.STATS.put(`stats:sessions:${name}`, gameSessions.toString());

    if (body?.isFirstPlay) {
        const uniqueGame = parseInt(await env.STATS.get(`stats:players:unique:${name}`) || "0", 10) + 1;
        await env.STATS.put(`stats:players:unique:${name}`, uniqueGame.toString());
    }

    if (body?.isNewPlayer) {
        const uniquePlayers = parseInt(await env.STATS.get("stats:players:unique") || "0", 10) + 1;
        await env.STATS.put("stats:players:unique", uniquePlayers.toString());
    }

    return new Response(null, { status: 204 })
}