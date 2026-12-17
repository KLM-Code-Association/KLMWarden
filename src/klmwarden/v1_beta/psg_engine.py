import random as rd
import clipboard as cb
def pg8():
    chars = ("abcdefghijklmnopqrstuvwxyz"
             "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
             "0123456789"
             "!@#$%^&*")
    password = "".join(rd.choices(chars, k=8))
    print(password)
    cb.copy_to_clipboard(password)
    return password

def pg16():
    chars = ("abcdefghijklmnopqrstuvwxyz"
             "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
             "0123456789"
             "!@#$%^&*")
    password = "".join(rd.choices(chars, k=16))
    print(password)
    cb.copy_to_clipboard(password)
    return password