import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import { Logo } from '@/components/Logo';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    children: ReactNode;
}

const sections = [
    { href: '/dashboard', label: 'Overview', matches: ['/dashboard'] },
    { href: '/projects', label: 'Projects', matches: ['/projects', '/monitors'] },
];

export default function AppLayout({ title, children }: Props) {
    const { props, url } = usePage<SharedProps>();

    return (
        <>
            <Head title={title} />
            <a
                href="#content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-md focus:bg-surface focus:px-3 focus:py-2"
            >
                Skip to content
            </a>

            <header className="sticky top-0 z-40 px-3 pt-3 sm:px-6 sm:pt-4">
                <nav
                    aria-label="Main"
                    className="mx-auto flex max-w-6xl items-center gap-1 rounded-2xl border border-line bg-surface/85 p-1.5 shadow-float backdrop-blur-md sm:gap-2"
                >
                    <Link
                        href="/dashboard"
                        className="flex items-center gap-2 rounded-xl px-2.5 py-1.5 font-bold tracking-tight"
                    >
                        <Logo />
                        <span className="sr-only sm:not-sr-only">PulseStack</span>
                    </Link>

                    <ul className="flex items-center gap-0.5">
                        {sections.map((section) => {
                            const active = section.matches.some((prefix) => url.startsWith(prefix));

                            return (
                                <li key={section.href}>
                                    <Link
                                        href={section.href}
                                        aria-current={active ? 'page' : undefined}
                                        className="relative block rounded-xl px-3 py-1.5 text-sm font-medium text-muted transition-colors hover:text-ink aria-[current=page]:bg-sunken aria-[current=page]:text-ink"
                                    >
                                        {section.label}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>

                    <div className="ml-auto flex items-center gap-1">
                        <ThemeToggle />
                        {props.auth.user && (
                            <Link
                                href="/logout"
                                method="delete"
                                as="button"
                                title={`Signed in as ${props.auth.user.email}`}
                                className="rounded-xl px-3 py-1.5 text-sm font-medium text-muted transition-colors hover:bg-sunken hover:text-ink"
                            >
                                Sign out
                            </Link>
                        )}
                    </div>
                </nav>
            </header>

            <main id="content" className="mx-auto max-w-6xl px-4 pt-8 pb-24 sm:px-6 sm:pt-12">
                {children}
            </main>

            <Toast />
        </>
    );
}

function ThemeToggle() {
    const [dark, setDark] = useState(() => document.documentElement.classList.contains('dark'));

    useEffect(() => {
        document.documentElement.classList.toggle('dark', dark);
    }, [dark]);

    function toggle() {
        localStorage.setItem('theme', dark ? 'light' : 'dark');
        setDark(!dark);
    }

    return (
        <button
            type="button"
            onClick={toggle}
            aria-label="Dark theme"
            aria-pressed={dark}
            className="grid size-8 place-items-center rounded-xl text-muted transition-colors hover:bg-sunken hover:text-ink"
        >
            <svg viewBox="0 0 20 20" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.6">
                {dark ? (
                    <path d="M16.5 12.3A7 7 0 0 1 7.7 3.5a7 7 0 1 0 8.8 8.8Z" strokeLinejoin="round" />
                ) : (
                    <>
                        <circle cx="10" cy="10" r="3.4" />
                        <path
                            d="M10 1.8v2M10 16.2v2M1.8 10h2M16.2 10h2M4.2 4.2l1.4 1.4M14.4 14.4l1.4 1.4M4.2 15.8l1.4-1.4M14.4 5.6l1.4-1.4"
                            strokeLinecap="round"
                        />
                    </>
                )}
            </svg>
        </button>
    );
}

function Toast() {
    const { flash } = usePage();
    const [toast, setToast] = useState<{ text: string; key: object } | null>(null);

    useEffect(() => {
        if (typeof flash.toast === 'string') setToast({ text: flash.toast, key: flash });
    }, [flash]);

    useEffect(() => {
        if (!toast) return;
        const timer = setTimeout(() => setToast(null), 4_500);
        return () => clearTimeout(timer);
    }, [toast]);

    return (
        <div
            role="status"
            aria-live="polite"
            className="pointer-events-none fixed inset-x-0 bottom-6 z-50 flex justify-center px-4"
        >
            {toast && (
                <p className="animate-rise pointer-events-auto flex items-center gap-2.5 rounded-xl bg-ink py-2.5 pr-4 pl-3 text-sm font-medium text-paper shadow-float">
                    <svg
                        viewBox="0 0 16 16"
                        className="size-4 text-up"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                    >
                        <path d="m3.5 8.5 3 3 6-7" strokeLinecap="round" strokeLinejoin="round" />
                    </svg>
                    {toast.text}
                </p>
            )}
        </div>
    );
}
