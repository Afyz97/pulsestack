import { Form, Link } from '@inertiajs/react';

import { Input, buttonClass } from '@/components/Field';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Sign in" heading="Sign in to your monitors">
            <Form
                action="/login"
                method="post"
                transform={(data) => ({ ...data, remember: data.remember === '1' })}
                resetOnError={['password']}
                className="grid gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <Input
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2.5 text-sm">
                            <input type="checkbox" name="remember" value="1" className="size-4 accent-signal" />
                            Keep me signed in on this device
                        </label>
                        <button type="submit" disabled={processing} className={buttonClass()}>
                            {processing ? 'Signing in…' : 'Sign in'}
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-8 text-sm text-muted">
                New to PulseStack?{' '}
                <Link href="/register" className="font-semibold text-signal underline-offset-4 hover:underline">
                    Create an account
                </Link>
            </p>
        </AuthLayout>
    );
}
