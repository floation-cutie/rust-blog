// Only the loopback preview injects this script.
const version = document.currentScript.dataset.version;
async function checkPreview() {
  try {
    const response = await fetch("/__dev/version", { cache: "no-store" });
    if (response.ok && (await response.text()) !== version) {
      location.reload();
      return;
    }
  } catch {
    // A code rebuild can briefly replace the preview process.
  }
  setTimeout(checkPreview, document.hidden ? 5000 : 800);
}
checkPreview();
