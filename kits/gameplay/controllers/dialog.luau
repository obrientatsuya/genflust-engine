--!strict
-- Dialog kit (ENG-06-14): scalar page/state machine, no UI or layout in core.
local Dialog = {}

function Dialog.on_message(self: any, e: number, name: string, payload: any)
  if type(payload) ~= "table" then payload = {} end
  if name == "dialog_open" then
    local pages = type(payload.pages) == "number" and payload.pages or 1
    if pages < 1 then pages = 1 end
    ent.set(e, "dialog_open", 1)
    ent.set(e, "page", 1)
    ent.set(e, "pages", pages)
    evt.emit("dialog_changed", { entity = e, page = 1, pages = pages })
  elseif name == "dialog_next" and ent.get(e, "dialog_open") == 1 then
    local page = (ent.get(e, "page") or 1) + 1
    local pages = ent.get(e, "pages") or 1
    if page > pages then
      ent.set(e, "dialog_open", 0)
      ent.set(e, "page", pages)
      evt.emit("dialog_closed", { entity = e })
    else
      ent.set(e, "page", page)
      evt.emit("dialog_changed", { entity = e, page = page, pages = pages })
    end
  elseif name == "dialog_close" then
    ent.set(e, "dialog_open", 0)
    evt.emit("dialog_closed", { entity = e })
  end
end

return Dialog