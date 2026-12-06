import { Suspense } from "react";
import { AuthSplitPage } from "@/components/AuthSplitPage";

export default function LoginPage() {
  return (
    <Suspense fallback={null}>
      <AuthSplitPage mode="login" />
    </Suspense>
  );
}
