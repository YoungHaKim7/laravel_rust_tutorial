import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../layouts/AppLayout';

type TodoFilter = 'all' | 'active' | 'completed';

interface Todo {
    id: number;
    title: string;
    completed: boolean;
    created_at: string;
    updated_at: string;
}

interface TodoCounts {
    total: number;
    active: number;
    completed: number;
}

interface Props {
    todos: Todo[];
    filter: TodoFilter;
    counts: TodoCounts;
}

const MAX_LENGTH = 255;

export default function Index({ todos, filter, counts }: Props) {
    function clearCompleted() {
        router.delete(withFilter('/completed-todos', filter), { preserveScroll: true });
    }

    return (
        <AppLayout>
            <Head title="Todos" />

            <NewTodoForm filter={filter} />

            <div className="mt-6 overflow-hidden rounded-xl border border-stone-200 bg-white shadow-sm">
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-stone-200 px-4 py-3">
                    <div className="flex items-center gap-1 text-sm" role="tablist" aria-label="Filter todos">
                        <FilterTab label="All" count={counts.total} active={filter === 'all'} href="/todos" />
                        <FilterTab
                            label="Active"
                            count={counts.active}
                            active={filter === 'active'}
                            href="/todos?filter=active"
                        />
                        <FilterTab
                            label="Completed"
                            count={counts.completed}
                            active={filter === 'completed'}
                            href="/todos?filter=completed"
                        />
                    </div>

                    {counts.completed > 0 && (
                        <button
                            type="button"
                            onClick={clearCompleted}
                            className="rounded-md px-2.5 py-1 text-xs font-medium text-stone-500 hover:bg-red-50 hover:text-red-600"
                        >
                            Clear completed
                        </button>
                    )}
                </div>

                <ul className="divide-y divide-stone-200">
                    {todos.length === 0 && (
                        <li className="p-8 text-center text-sm text-stone-500">{emptyMessage(filter)}</li>
                    )}
                    {todos.map((todo) => (
                        <TodoItem key={todo.id} todo={todo} filter={filter} />
                    ))}
                </ul>

                {counts.total > 0 && (
                    <div className="flex items-center justify-between border-t border-stone-200 bg-stone-50/60 px-4 py-2.5 text-xs text-stone-500">
                        <span>
                            {counts.active} {counts.active === 1 ? 'task' : 'tasks'} remaining
                        </span>
                        <span>
                            {counts.completed} of {counts.total} completed
                        </span>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}

function NewTodoForm({ filter }: { filter: TodoFilter }) {
    const [length, setLength] = useState(0);

    return (
        <Form
            action={withFilter('/todos', filter)}
            method="post"
            resetOnSuccess
            onSuccess={() => setLength(0)}
            className="rounded-xl border border-stone-200 bg-white p-4 shadow-sm"
        >
            {({ errors, processing }) => (
                <>
                    <div className="flex gap-2">
                        <input
                            type="text"
                            name="title"
                            placeholder="What needs to be done?"
                            autoFocus
                            onChange={(event) => setLength(event.target.value.length)}
                            className="min-w-0 flex-1 rounded-md border border-stone-300 px-3 py-2 text-sm outline-none focus:border-[#F53003] focus:ring-2 focus:ring-[#F53003]/20"
                        />
                        <button
                            disabled={processing}
                            className="shrink-0 rounded-md bg-[#F53003] px-4 py-2 text-sm font-medium text-white hover:bg-[#d92a02] disabled:opacity-50"
                        >
                            Add
                        </button>
                    </div>

                    <div className="mt-2 flex items-center justify-between gap-2">
                        <div>{errors.title && <p className="text-sm text-red-600">{errors.title}</p>}</div>
                        <span className={`text-xs ${length > MAX_LENGTH ? 'text-red-600' : 'text-stone-400'}`}>
                            {length}/{MAX_LENGTH}
                        </span>
                    </div>
                </>
            )}
        </Form>
    );
}

function FilterTab({ label, count, active, href }: { label: string; count: number; active: boolean; href: string }) {
    return (
        <Link
            href={href}
            preserveScroll
            role="tab"
            aria-selected={active}
            className={`inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 font-medium transition ${
                active ? 'bg-stone-900 text-white' : 'text-stone-600 hover:bg-stone-100'
            }`}
        >
            <span>{label}</span>
            <span className={`text-xs ${active ? 'text-stone-300' : 'text-stone-400'}`}>{count}</span>
        </Link>
    );
}

function TodoItem({ todo, filter }: { todo: Todo; filter: TodoFilter }) {
    const [editing, setEditing] = useState(false);
    const [toggling, setToggling] = useState(false);

    function toggle() {
        const url = withFilter(`/todos/${todo.id}/completion`, filter);
        const options = {
            preserveScroll: true,
            onStart: () => setToggling(true),
            onFinish: () => setToggling(false),
        };

        if (todo.completed) {
            router.delete(url, options);
        } else {
            router.post(url, {}, options);
        }
    }

    function destroy() {
        router.delete(withFilter(`/todos/${todo.id}`, filter), { preserveScroll: true });
    }

    return (
        <li className="flex items-start gap-3 p-4">
            <button
                type="button"
                role="checkbox"
                aria-checked={todo.completed}
                aria-label={todo.completed ? `Mark "${todo.title}" as incomplete` : `Mark "${todo.title}" as complete`}
                disabled={toggling}
                onClick={toggle}
                className={`mt-0.5 grid size-5 shrink-0 place-items-center rounded-full border transition disabled:opacity-50 ${
                    todo.completed
                        ? 'border-[#F53003] bg-[#F53003] text-white'
                        : 'border-stone-300 bg-white hover:border-[#F53003]'
                }`}
            >
                {todo.completed && (
                    <svg viewBox="0 0 16 16" fill="none" className="size-3" aria-hidden="true">
                        <path
                            d="M3.5 8.5L6.5 11.5L12.5 4.5"
                            stroke="currentColor"
                            strokeWidth="2.2"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                        />
                    </svg>
                )}
            </button>

            <div className="min-w-0 flex-1">
                {editing ? (
                    <Form
                        action={withFilter(`/todos/${todo.id}`, filter)}
                        method="put"
                        options={{ preserveScroll: true }}
                        onSuccess={() => setEditing(false)}
                    >
                        {({ errors, processing }) => (
                            <>
                                <input
                                    type="text"
                                    name="title"
                                    defaultValue={todo.title}
                                    autoFocus
                                    onKeyDown={(event) => {
                                        if (event.key === 'Escape') setEditing(false);
                                    }}
                                    className="w-full rounded-md border border-stone-300 px-3 py-1.5 text-sm outline-none focus:border-[#F53003] focus:ring-2 focus:ring-[#F53003]/20"
                                />
                                {errors.title && <p className="mt-1 text-sm text-red-600">{errors.title}</p>}
                                <div className="mt-2 flex gap-2">
                                    <button
                                        disabled={processing}
                                        className="rounded-md bg-stone-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-stone-700 disabled:opacity-50"
                                    >
                                        Save
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setEditing(false)}
                                        className="rounded-md px-3 py-1.5 text-xs text-stone-600 hover:bg-stone-100"
                                    >
                                        Cancel
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                ) : (
                    <div className="flex items-start justify-between gap-3">
                        <div className="min-w-0 flex-1">
                            <p
                                className={`break-words text-sm leading-6 ${
                                    todo.completed ? 'text-stone-400 line-through' : 'text-stone-800'
                                }`}
                            >
                                {todo.title}
                            </p>
                            <p
                                className="mt-0.5 text-xs text-stone-400"
                                title={new Date(todo.created_at).toLocaleString()}
                            >
                                Added {timeAgo(todo.created_at)}
                            </p>
                        </div>

                        <div className="flex shrink-0 gap-1 text-xs">
                            <button
                                type="button"
                                onClick={() => setEditing(true)}
                                className="rounded px-2 py-1 text-stone-500 hover:bg-stone-100"
                            >
                                Edit
                            </button>
                            <button
                                type="button"
                                onClick={destroy}
                                className="rounded px-2 py-1 text-stone-500 hover:bg-red-50 hover:text-red-600"
                            >
                                Delete
                            </button>
                        </div>
                    </div>
                )}
            </div>
        </li>
    );
}

function withFilter(path: string, filter: TodoFilter): string {
    return filter === 'all' ? path : `${path}?filter=${filter}`;
}

function emptyMessage(filter: TodoFilter): string {
    if (filter === 'active') return 'All caught up! No active tasks.';
    if (filter === 'completed') return 'No completed tasks yet.';
    return 'No tasks yet. Add your first one above!';
}

function timeAgo(timestamp: string): string {
    const seconds = Math.round((new Date(timestamp).getTime() - Date.now()) / 1000);
    const format = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });
    const units: [Intl.RelativeTimeFormatUnit, number][] = [
        ['day', 86400],
        ['hour', 3600],
        ['minute', 60],
    ];

    for (const [unit, size] of units) {
        if (Math.abs(seconds) >= size) return format.format(Math.round(seconds / size), unit);
    }

    return 'just now';
}
