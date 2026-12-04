/** Mirrors the Rust models and `props!` payloads. Timestamps arrive as RFC 3339 strings in UTC. */

export type Status = 'pending' | 'up' | 'down';

export interface Project {
    id: number;
    user_id: number;
    name: string;
    description: string | null;
    created_at: string;
    updated_at: string;
    monitors?: Monitor[];
}

export interface Monitor {
    id: number;
    project_id: number;
    name: string;
    url: string;
    interval_seconds: number;
    timeout_ms: number;
    failure_threshold: number;
    is_paused: boolean;
    status: Status;
    consecutive_failures: number;
    last_response_ms: number | null;
    last_checked_at: string | null;
    next_check_at: string;
    created_at: string;
    updated_at: string;
    project?: Project;
}

export interface Beat {
    is_up: boolean;
    response_time_ms: number | null;
    checked_at: string;
}

export interface MonitorRow extends Monitor {
    uptime_24h: number | null;
    beats: Beat[];
}

export interface Bucket {
    at: string;
    avg_ms: number | null;
    max_ms: number | null;
    checks: number;
    failures: number;
}

export interface Check {
    id: number;
    monitor_id: number;
    is_up: boolean;
    status_code: number | null;
    response_time_ms: number | null;
    error: string | null;
    checked_at: string;
}

export interface Incident {
    id: number;
    monitor_id: number;
    cause: string;
    started_at: string;
    resolved_at: string | null;
    created_at: string;
    updated_at: string;
    monitor?: Monitor;
}

export interface SharedProps {
    name: string;
    auth: { user: { id: number; name: string; email: string } | null };
    [key: string]: unknown;
}
