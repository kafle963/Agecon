"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter, useSearchParams } from "next/navigation";
import { Eye, EyeOff } from "lucide-react";
import { SpaceParticleHands } from "@/components/SpaceParticleHands";
import { useToast } from "@/components/ui/Toast";

interface AuthSplitPageProps {
  mode: "login" | "signup";
}

export function AuthSplitPage({ mode }: AuthSplitPageProps) {
  const router = useRouter();
  const searchParams = useSearchParams();
  const { notify } = useToast();

  const [email, setEmail] = useState("");
  const [businessName, setBusinessName] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const prefill = searchParams.get("email");
    if (prefill) setEmail(prefill);
  }, [searchParams]);

  const completeAuth = async (
    userEmail: string,
    workspaceName: string,
    userPassword: string,
  ) => {
    try {
      const res = await fetch("/api/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ email: userEmail, password: userPassword }),
      });
      if (!res.ok) {
        const errBody = await res.json().catch(() => ({}));
        setError(errBody?.message || "Invalid credentials.");
        return;
      }
    } catch {
      setError("Unable to verify login right now.");
      return;
    }

    try {
      localStorage.setItem(
        "Agecon_user",
        JSON.stringify({
          email: userEmail,
          name: userEmail.split("@")[0],
          business: workspaceName,
        }),
      );
    } catch {
      // Ignore storage errors in private browsing
    }

    notify(
      mode === "signup"
        ? "Account created. Opening workspace."
        : "Signed in to Agecon.",
      "success",
    );
    router.push("/overview");
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (!email.trim() || !email.includes("@")) {
      setError("Enter a valid email address.");
      return;
    }
    if (mode === "signup" && !businessName.trim()) {
      setError("Enter your business name.");
      return;
    }
    if (password.length < 6) {
      setError("Password must be at least 6 characters.");
      return;
    }
    await completeAuth(
      email.trim(),
      businessName.trim() || "Workspace",
      password,
    );
  };

  const handleGoogleContinue = async () => {
    setError(null);
    await completeAuth(
      email.trim() || "founder@Agecon.dev",
      businessName.trim() || "Workspace",
      password,
    );
  };

  return (
    <div className="min-h-screen grid grid-cols-1 lg:grid-cols-2 auth-right-gradient">
      {/* Left Half: Clean Light Sign Up / Log In Panel */}
      <div className="auth-light-panel flex flex-col justify-between px-6 sm:px-12 py-8 lg:rounded-r-[28px] shadow-2xl relative z-10">
        <div>
          <Link
            href="/"
            className="inline-flex items-center gap-2.5 font-display font-medium text-[17px] tracking-tight"
          >
            <span className="h-8 w-8 rounded-xl auth-primary-cta flex items-center justify-center text-[12px] font-semibold">
              AL
            </span>
            <span>Agecon</span>
          </Link>
        </div>

        <div className="w-full max-w-[380px] mx-auto py-10 space-y-6">
          <div className="text-center space-y-1.5">
            <h1 className="font-display text-[28px] sm:text-[31px] font-medium tracking-[-0.02em]">
              {mode === "signup" ? "Create your account" : "Welcome back"}
            </h1>
            <p className="auth-light-muted text-[14px]">
              {mode === "signup"
                ? "Set up takes about a minute."
                : "Sign in to manage your agent endpoints."}
            </p>
          </div>

          <button
            type="button"
            onClick={handleGoogleContinue}
            className="auth-light-social w-full py-2.5 px-4 flex items-center justify-center gap-2.5 text-[14px] font-medium cursor-pointer"
          >
            <svg className="h-4 w-4" viewBox="0 0 24 24" aria-hidden="true">
              <path
                fill="#4285F4"
                d="M23.745 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.6c-.29 1.52-1.14 2.82-2.4 3.68v3.05h3.88c2.27-2.09 3.665-5.17 3.665-8.97z"
              />
              <path
                fill="#34A853"
                d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.88-3.05c-1.08.72-2.45 1.16-4.05 1.16-3.12 0-5.77-2.11-6.72-4.96H1.29v3.14C3.26 21.3 7.31 24 12 24z"
              />
              <path
                fill="#FBBC05"
                d="M5.28 14.24c-.24-.72-.38-1.49-.38-2.24s.14-1.52.38-2.24V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.99-3.14z"
              />
              <path
                fill="#EA4335"
                d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.99 3.14c.95-2.85 3.6-4.96 6.72-4.96z"
              />
            </svg>
            <span>Continue with Google</span>
          </button>

          <div className="flex items-center gap-3 text-[12px] auth-light-muted">
            <span className="flex-1 h-px bg-[var(--auth-light-border)]" />
            <span>or</span>
            <span className="flex-1 h-px bg-[var(--auth-light-border)]" />
          </div>

          <form onSubmit={handleSubmit} className="space-y-4">
            <div className="space-y-1.5">
              <label className="block text-[13px] font-medium">Email address</label>
              <input
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="Enter your email address"
                className="auth-light-input w-full px-3.5 py-2.5"
              />
            </div>

            {mode === "signup" && (
              <div className="space-y-1.5">
                <label className="block text-[13px] font-medium">Business name</label>
                <input
                  type="text"
                  value={businessName}
                  onChange={(e) => setBusinessName(e.target.value)}
                  placeholder="Northside Dental Studio"
                  className="auth-light-input w-full px-3.5 py-2.5"
                />
              </div>
            )}

            <div className="space-y-1.5">
              <label className="block text-[13px] font-medium">Password</label>
              <div className="relative">
                <input
                  type={showPassword ? "text" : "password"}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder={mode === "signup" ? "Create a password" : "Enter your password"}
                  className="auth-light-input w-full pl-3.5 pr-10 py-2.5"
                />
                <button
                  type="button"
                  onClick={() => setShowPassword(!showPassword)}
                  className="absolute right-3 top-1/2 -translate-y-1/2 auth-light-muted cursor-pointer"
                  aria-label={showPassword ? "Hide password" : "Show password"}
                >
                  {showPassword ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                </button>
              </div>
            </div>

            {error && <p className="text-[12.5px] text-[var(--color-error)]">{error}</p>}

            <button
              type="submit"
              className="auth-primary-cta w-full py-2.5 px-5 text-[14px] font-medium leading-none cursor-pointer"
            >
              Continue
            </button>
          </form>

          <p className="text-center text-[13px] auth-light-muted pt-1">
            {mode === "signup" ? (
              <>
                Already have an account?{" "}
                <Link href="/login" className="font-medium underline underline-offset-4">
                  Log in
                </Link>
              </>
            ) : (
              <>
                Need an account?{" "}
                <Link href="/signup" className="font-medium underline underline-offset-4">
                  Sign up
                </Link>
              </>
            )}
          </p>
        </div>

        <div className="text-center text-[12px] auth-light-muted">
          <Link href="/overview" className="hover:underline underline-offset-4">
            Open Console without signing in
          </Link>
        </div>
      </div>

      {/* Right Half: Cosmic Midnight Navy Gradient + Procedural Fine Particle Wave */}
      <div className="relative hidden lg:flex flex-col justify-between p-12 xl:p-16 overflow-hidden">
        <div className="absolute inset-0 pointer-events-none">
          <SpaceParticleHands variant="wave" />
        </div>

        <div className="relative z-10 max-w-md pt-6">
          <h2 className="font-display text-[36px] xl:text-[42px] font-medium leading-[1.12] tracking-[-0.025em]">
            Every customer agent,{" "}
            <span className="dusk-hero-muted font-normal">
              answered from verified site data before morning.
            </span>
          </h2>
        </div>

        <div className="relative z-10 max-w-md rounded-[22px] border border-[var(--dusk-hero-glass-border)] bg-[var(--dusk-hero-glass)] backdrop-blur-md p-6 space-y-4">
          <p className="text-[14.5px] leading-[1.6]">
            &ldquo;External AI agents now confirm our insurance coverage and open hygiene slots in
            milliseconds without interrupting our front desk.&rdquo;
          </p>
          <div className="flex items-center gap-3">
            <span className="dusk-initial">NS</span>
            <div>
              <div className="text-[13px] font-medium">Dr. Maya Chen</div>
              <div className="dusk-hero-muted text-[12px]">Northside Dental Studio</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
