import { Download } from "@/components/Download";
import { Features } from "@/components/Features";
import { Footer } from "@/components/Footer";
import { Hero } from "@/components/Hero";
import { Nav } from "@/components/Nav";
import { Shortcuts } from "@/components/Shortcuts";
import { Speed } from "@/components/Speed";
import { Support } from "@/components/Support";

export default function Home() {
  return (
    <>
      <Nav />
      <main>
        <Hero />
        <Features />
        <Speed />
        <Shortcuts />
        <Download />
        <Support />
      </main>
      <Footer />
    </>
  );
}
