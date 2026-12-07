import { Download } from "@/components/landing/Download";
import { Features } from "@/components/landing/Features";
import { Hero } from "@/components/landing/Hero";
import { Shortcuts } from "@/components/landing/Shortcuts";
import { Speed } from "@/components/landing/Speed";
import { Support } from "@/components/landing/Support";

export default function Home() {
  return (
    <main>
      <Hero />
      <Features />
      <Speed />
      <Shortcuts />
      <Download />
      <Support />
    </main>
  );
}
