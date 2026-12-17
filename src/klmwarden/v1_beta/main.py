import psg_engine as pe
import pss_psl as pssl

def main():
   while True:
        inpt = input("<KLMWarden>:").strip()
        if inpt in ("exit", "quit"):
            break
        if inpt == "klmw g8":
            pe.pg8()
        elif inpt == "klmw g16":
            pe.pg16()
        elif inpt == "klmw svp":
            pssl.savep()
        elif inpt == "klmw list -p":
            pssl.listp()
        elif inpt == "klmw help":
            help()
        else:
            print("Unknown command. Type 'klmw help' for available commands.")

def help():
    print("Available commands:")
    print("pg8:Generates a 8 digit long password")
    print("pg16:Generates a 16 digit long password")
    print("svp:Saves the domain and the password to the account of the domain")
    print("list -p:Lists all passwords and the corresponding domains")


if __name__ == "__main__":
    main()
