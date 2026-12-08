import { NextRequest, NextResponse } from "next/server";
import { hasValidSessionCookie } from "@/lib/session";

function getBackendBaseUrl(): string {
  return (
    process.env.BACKEND_API_URL ||
    process.env.NEXT_PUBLIC_API_URL ||
    "http://127.0.0.1:8000"
  ).replace(/\/+$/, "");
}

async function proxyRequest(
  req: NextRequest,
  context: { params: { path: string[] } },
) {
  if (!hasValidSessionCookie()) {
    return NextResponse.json(
      { message: "Authentication required" },
      { status: 401 },
    );
  }

  const segments = context.params.path || [];
  const targetPath = `/api/${segments.join("/")}`;
  const search = req.nextUrl.search || "";
  const targetUrl = `${getBackendBaseUrl()}${targetPath}${search}`;

  const headers = new Headers();
  const contentType = req.headers.get("content-type");
  if (contentType) headers.set("content-type", contentType);

  const adminKey = process.env.ADMIN_API_KEY?.trim();
  if (adminKey) {
    headers.set("x-admin-key", adminKey);
  }

  const hasBody = !["GET", "HEAD"].includes(req.method);
  const body = hasBody ? await req.arrayBuffer() : undefined;

  try {
    const upstream = await fetch(targetUrl, {
      method: req.method,
      headers,
      body,
      cache: "no-store",
    });

    const responseText = await upstream.text();
    return new NextResponse(responseText, {
      status: upstream.status,
      headers: {
        "content-type":
          upstream.headers.get("content-type") || "application/json",
      },
    });
  } catch {
    return NextResponse.json(
      { message: "Unable to reach backend service" },
      { status: 502 },
    );
  }
}

export const GET = proxyRequest;
export const POST = proxyRequest;
export const PATCH = proxyRequest;
export const PUT = proxyRequest;
export const DELETE = proxyRequest;
