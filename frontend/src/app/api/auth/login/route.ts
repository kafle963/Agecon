import { NextRequest, NextResponse } from "next/server";
import {
  SESSION_COOKIE_NAME,
  constantTimeEqual,
  createSessionToken,
  isServerAuthRequired,
} from "@/lib/session";

export async function POST(req: NextRequest) {
  let body: { email?: string; password?: string } = {};
  try {
    body = await req.json();
  } catch {
    return NextResponse.json({ message: "Invalid JSON body" }, { status: 400 });
  }

  const email = (body.email || "").trim();
  const password = body.password || "";

  if (!email || !email.includes("@")) {
    return NextResponse.json(
      { message: "Enter a valid email address." },
      { status: 400 },
    );
  }

  if (isServerAuthRequired()) {
    const expected = (
      process.env.ADMIN_PASSWORD ||
      process.env.ADMIN_API_KEY ||
      ""
    ).trim();
    if (!expected || !constantTimeEqual(password, expected)) {
      return NextResponse.json(
        { message: "Invalid admin credentials." },
        { status: 401 },
      );
    }
  }

  const token = createSessionToken(email);
  const res = NextResponse.json({ ok: true, email });
  res.cookies.set(SESSION_COOKIE_NAME, token, {
    httpOnly: true,
    secure: process.env.NODE_ENV === "production",
    sameSite: "lax",
    path: "/",
    maxAge: 60 * 60 * 24 * 7,
  });
  return res;
}
