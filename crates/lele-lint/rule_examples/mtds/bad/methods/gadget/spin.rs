pub fn spin(gadget: &mut Gadget) {
    let next = gadget.count + 1;
    gadget.count = next;
}
