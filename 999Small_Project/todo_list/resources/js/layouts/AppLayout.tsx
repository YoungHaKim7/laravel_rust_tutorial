import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, user, status } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-800">
            <header className="border-b border-stone-200 bg-white">
                <nav className="mx-auto flex max-w-2xl items-center justify-between px-4 py-3">
                    <Link href={user ? '/todos' : '/'} className="flex items-center gap-2 font-semibold tracking-tight">
                        <span className="grid size-7 place-items-center rounded-md bg-[#F53003] text-white">
                            <svg viewBox="0 0 16 16" fill="none" className="size-4" aria-hidden="true">
                                <path
                                    d="M3.5 8.5L6.5 11.5L12.5 4.5"
                                    stroke="currentColor"
                                    strokeWidth="2"
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                />
                            </svg>
                        </span>
                        {name}
                    </Link>

                    {user ? (
                        <div className="flex items-center gap-4 text-sm">
                            <span className="text-stone-500">{user.name}</span>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="rounded-md px-2 py-1 text-stone-600 hover:bg-stone-100"
                            >
                                Log out
                            </Link>
                        </div>
                    ) : (
                        <div className="flex items-center gap-2 text-sm">
                            <Link href="/login" className="rounded-md px-3 py-1.5 hover:bg-stone-100">
                                Log in
                            </Link>
                            <Link
                                href="/register"
                                className="rounded-md bg-stone-900 px-3 py-1.5 text-white hover:bg-stone-700"
                            >
                                Register
                            </Link>
                        </div>
                    )}
                </nav>
            </header>

            <main className="mx-auto max-w-2xl px-4 py-8">
                {status && (
                    <div
                        role="status"
                        className="mb-6 rounded-lg border border-stone-200 bg-white px-4 py-3 text-sm text-stone-700 shadow-sm"
                    >
                        {status}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
