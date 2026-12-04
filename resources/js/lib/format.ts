const relative = new Intl.RelativeTimeFormat('en', { numeric: 'auto', style: 'long' });

export function ago(iso: string | null, now = Date.now()): string {
    if (!iso) return 'never';

    const seconds = Math.round((new Date(iso).getTime() - now) / 1000);
    const abs = Math.abs(seconds);

    if (abs < 45) return seconds <= 0 ? 'just now' : 'in a moment';
    if (abs < 3_600) return relative.format(Math.round(seconds / 60), 'minute');
    if (abs < 86_400) return relative.format(Math.round(seconds / 3_600), 'hour');
    return relative.format(Math.round(seconds / 86_400), 'day');
}

export function duration(from: string, to: string | null, now = Date.now()): string {
    const minutes = Math.max(0, Math.round(((to ? new Date(to).getTime() : now) - new Date(from).getTime()) / 60_000));

    if (minutes < 1) return 'under a minute';
    if (minutes < 60) return `${minutes} min`;

    const hours = Math.floor(minutes / 60);
    if (hours < 48) return minutes % 60 ? `${hours} h ${minutes % 60} min` : `${hours} h`;

    return `${Math.floor(hours / 24)} days`;
}

export function ms(value: number | null | undefined): string {
    if (value == null) return '–';
    if (value >= 1_000) return `${(value / 1_000).toFixed(value >= 10_000 ? 0 : 2)} s`;
    return `${Math.round(value)} ms`;
}

export function percent(ratio: number | null | undefined): string {
    if (ratio == null) return 'No data';
    if (ratio >= 1) return '100%';
    // Never round 99.996% up to a misleading 100%.
    return `${(Math.floor(ratio * 10_000) / 100).toFixed(2)}%`;
}

export function every(seconds: number): string {
    if (seconds < 60) return `every ${seconds} s`;
    if (seconds < 3_600) return seconds === 60 ? 'every minute' : `every ${Math.round(seconds / 60)} min`;
    return seconds === 3_600 ? 'every hour' : `every ${Math.round(seconds / 3_600)} h`;
}

export function clock(iso: string, withDate = false): string {
    return new Date(iso).toLocaleString(undefined, {
        hour: '2-digit',
        minute: '2-digit',
        ...(withDate ? { month: 'short', day: 'numeric' } : {}),
    });
}

export function host(url: string): string {
    try {
        const parsed = new URL(url);
        return parsed.host + (parsed.pathname === '/' ? '' : parsed.pathname);
    } catch {
        return url;
    }
}
