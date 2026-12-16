#!/usr/bin/env python3
"""Block: รวมปุ่ม Block/Insert เป็นปุ่มเดียวมีเมนู Make / Insert (ต้องลง fix_block85 ก่อน)"""
import subprocess, sys, tempfile, os

PATCH = r'''diff --git a/src/window.ui b/src/window.ui
--- a/src/window.ui
+++ b/src/window.ui
@@ -619,12 +619,6 @@
                                 <property name="tooltip-text">Trim (T)</property>
                               </object>
                             </child>
-                            <child>
-                              <object class="GtkButton" id="btn_block">
-                                <property name="icon-name">block-make-symbolic</property>
-                                <property name="tooltip-text">Block (B, select objects first)</property>
-                              </object>
-                            </child>
                           </object>
                         </child>
                         <child>
@@ -713,9 +707,31 @@
                               </object>
                             </child>
                             <child>
-                              <object class="GtkButton" id="btn_insert">
-                                <property name="icon-name">block-insert-symbolic</property>
-                                <property name="tooltip-text">Insert block (I)</property>
+                              <object class="GtkMenuButton" id="btn_blocks">
+                                <property name="icon-name">block-make-symbolic</property>
+                                <property name="tooltip-text">Blocks: Make (B), Insert (I)</property>
+                                <property name="direction">left</property>
+                                <property name="popover">
+                                  <object class="GtkPopover">
+                                    <child>
+                                      <object class="GtkBox">
+                                        <property name="orientation">vertical</property>
+                                        <child>
+                                          <object class="GtkButton" id="btn_b_make">
+                                            <property name="label">Make block (B)</property>
+                                            <property name="has-frame">false</property>
+                                          </object>
+                                        </child>
+                                        <child>
+                                          <object class="GtkButton" id="btn_b_insert">
+                                            <property name="label">Insert block (I)</property>
+                                            <property name="has-frame">false</property>
+                                          </object>
+                                        </child>
+                                      </object>
+                                    </child>
+                                  </object>
+                                </property>
                               </object>
                             </child>
                           </object>
diff --git a/src/window/imp.rs b/src/window/imp.rs
--- a/src/window/imp.rs
+++ b/src/window/imp.rs
@@ -141,9 +141,11 @@
     #[template_child]
     pub btn_copy: TemplateChild<gtk::Button>,
     #[template_child]
-    pub btn_block: TemplateChild<gtk::Button>,
+    pub btn_blocks: TemplateChild<gtk::MenuButton>,
     #[template_child]
-    pub btn_insert: TemplateChild<gtk::Button>,
+    pub btn_b_make: TemplateChild<gtk::Button>,
+    #[template_child]
+    pub btn_b_insert: TemplateChild<gtk::Button>,
     #[template_child]
     pub btn_query: TemplateChild<gtk::MenuButton>,
     #[template_child]
@@ -947,16 +949,22 @@
             move |_| obj.set_tool(DrawingMode::CopyBase)
         ));
 
-        self.btn_block.connect_clicked(glib::clone!(
+        self.btn_b_make.connect_clicked(glib::clone!(
             #[weak]
             obj,
-            move |_| obj.cmd_block()
+            move |_| {
+                obj.imp().btn_blocks.popdown();
+                obj.cmd_block();
+            }
         ));
 
-        self.btn_insert.connect_clicked(glib::clone!(
+        self.btn_b_insert.connect_clicked(glib::clone!(
             #[weak]
             obj,
-            move |_| obj.cmd_insert()
+            move |_| {
+                obj.imp().btn_blocks.popdown();
+                obj.cmd_insert();
+            }
         ));
 
         self.btn_q_dist.connect_clicked(glib::clone!(
diff --git a/src/window/tools.rs b/src/window/tools.rs
--- a/src/window/tools.rs
+++ b/src/window/tools.rs
@@ -301,7 +301,7 @@
             }
         }
 
-        let buttons: [(&gtk::Button, DrawingMode); 25] = [
+        let buttons: [(&gtk::Button, DrawingMode); 23] = [
             (&imp.btn_select, DrawingMode::Select),
             (&imp.btn_line, DrawingMode::Line),
             (&imp.btn_circle, DrawingMode::Circle),
@@ -325,10 +325,14 @@
             (&imp.btn_text, DrawingMode::Text),
             (&imp.btn_move, DrawingMode::MoveBase),
             (&imp.btn_copy, DrawingMode::CopyBase),
-            (&imp.btn_block, DrawingMode::BlockBase),
-            (&imp.btn_insert, DrawingMode::InsertAt),
         ];
 
+        if matches!(mode, DrawingMode::BlockBase | DrawingMode::InsertAt) {
+            imp.btn_blocks.add_css_class("tool-active");
+        } else {
+            imp.btn_blocks.remove_css_class("tool-active");
+        }
+
         for (btn, m) in buttons {
             // ระหว่างลากย้าย (Move) ถือว่ายังอยู่ใน Select
             let active = m == mode || (m == DrawingMode::Select && mode == DrawingMode::Move);
'''

def run(args, **kw):
    return subprocess.run(args, capture_output=True, text=True, **kw)

if not os.path.isdir(".git") and run(["git", "rev-parse", "--git-dir"]).returncode != 0:
    sys.exit("ต้องรันใน repo (git) ที่ root")
with tempfile.NamedTemporaryFile("w", suffix=".patch", delete=False) as f:
    f.write(PATCH)
    path = f.name
try:
    if run(["git", "apply", "--check", "-R", path]).returncode == 0:
        sys.exit("already applied")
    chk = run(["git", "apply", "--check", path])
    if chk.returncode != 0:
        print("apply ไม่ได้ (ไฟล์ในเครื่องต่างจากที่ผมใช้ทำ patch):\n" + chk.stderr)
        print("ส่งข้อความด้านบนมาให้ผม จะทำ patch ให้ตรงกับไฟล์ของคุณ")
        sys.exit(1)
    r = run(["git", "apply", "--whitespace=nowarn", path])
    if r.returncode != 0:
        sys.exit(r.stderr)
    print("OK")
finally:
    os.unlink(path)
