import json as js

def savep():
    domain = (input("What is the domain to save?"))
    passw = (input("What is the password of the domain to save?"))
    with open(file="psdata.json",mode="w",encoding="utf-8") as file:
        js.dump({domain: passw}, file, indent=4)

def listp():
    with open(file="psdata.json",mode="r",encoding="utf-8") as file:
        data = js.load(file)
        print(data)
        return data
