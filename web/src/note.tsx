import { Response } from "@zonsh/ui";

/** A note as markdown. Response shows raw HTML as text and images as links, so what an agent wrote
 *  can't run or load anything. Single line breaks count, as people write notes. */
export default function Note({ text }: { text: string }) {
  return (
    <Response smooth={false} className="text-sm leading-relaxed">
      {text.replace(/([^\n])\n(?=[^\n])/g, "$1  \n")}
    </Response>
  );
}
