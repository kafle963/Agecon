import { Suspense } from "react";
import { AuthSplitPage } from "@/components/AuthSplitPage";

export default function SignupPage() {
  return (
    <Suspense fallback={null}>
      <AuthSplitPage mode="signup" />
    </Suspense>
  );
}
