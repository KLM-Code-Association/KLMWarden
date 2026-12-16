import tkinter as tk

def copy_to_clipboard(text):
    clipboard = tk.Tk()
    clipboard.withdraw()
    clipboard.clipboard_clear()
    clipboard.clipboard_append(text)
    clipboard.update()
    clipboard.destroy()
