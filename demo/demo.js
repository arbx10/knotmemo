"use strict";
(() => {
  const get = id => document.getElementById(id);
  const steps = [...document.querySelectorAll("ol li")];
  const pages = [...document.querySelectorAll(".page")];
  const choices = [...document.querySelectorAll('input[name="number"]')];
  function go(index) {
    pages.forEach((page, i) => {
      page.hidden = i !== index;
      if (i === index) steps[i].setAttribute("aria-current", "step");
      else steps[i].removeAttribute("aria-current");
      steps[i].classList.toggle("done", i < index);
    });
    get("status").textContent = "";
    pages[index].querySelector("h2").focus({preventScroll:true});
    const panel = document.querySelector(".panel");
    if (panel.getBoundingClientRect().top < 0) panel.scrollIntoView({block:"start"});
  }
  function reset(move) {
    choices.forEach(item => { item.checked = false; });
    get("next").disabled = true;
    get("phone").checked = get("site").checked = false;
    get("phone-row").hidden = true;
    get("email").checked = get("job").checked = true;
    get("fields").replaceChildren();
    get("raw").textContent = "";
    document.querySelector("details").open = false;
    if (move) go(0);
  }
  choices.forEach(item => item.addEventListener("change", () => {
    get("next").disabled = false;
    get("phone").checked = item.value === "new";
    get("phone-row").hidden = !get("phone").checked;
  }));
  get("next").onclick = () => go(1);
  get("previous").onclick = () => go(0);
  get("edit").onclick = () => go(1);
  get("reset").onclick = () => reset(true);
  get("preview").onclick = () => {
    const lines = ["BEGIN:VCARD", "VERSION:3.0", "N:Sample;Mira;;;", "FN:Mira Sample"];
    const fields = get("fields");
    fields.replaceChildren();
    function include(label, value, ...entries) {
      const key = document.createElement("dt"), text = document.createElement("dd");
      key.textContent = label;
      text.textContent = value;
      fields.append(key, text);
      lines.push(...entries);
    }
    include("Name", "Mira Sample");
    if (get("job").checked) include("Work", "Design lead · Example Studio", "ORG:Example Studio", "TITLE:Design lead");
    if (get("email").checked) include("Email", "mira@example.com", "EMAIL;TYPE=INTERNET,WORK:mira@example.com");
    if (get("site").checked) include("Portfolio", "example.com/mira", "URL:https://example.com/mira");
    if (choices[0].checked && get("phone").checked) include("Phone", "+1 202 555 0142", "TEL;TYPE=CELL:+12025550142");
    get("raw").textContent = [...lines, "END:VCARD", ""].join("\r\n");
    go(2);
  };
  get("save").onclick = () => {
    const file = new Blob([get("raw").textContent], {type:"text/vcard;charset=utf-8"});
    const link = document.createElement("a");
    link.href = URL.createObjectURL(file);
    link.download = "Mira-Sample.vcf";
    document.body.append(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(link.href), 30000);
    get("status").textContent = "Download requested. If blocked, copy the vCard text above.";
  };
  reset(false);
})();
